## Context

Logseq 0.10.15 binds `:editor/zoom-in` to `mod+.` on macOS and `alt+right` elsewhere, and `:editor/zoom-out` to `mod+,` and `alt+left` ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L349-L354)). Both sit in the `block-editing-only` group, so they act only while a block is edited ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L618-L647)).

- `zoom-in!` opens the edited block's route and edits the same block at the same caret position ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1188-L1198)).
- `zoom-out!` reads the zoomed block from the route. When its parent is a block, it opens the parent's route; otherwise it opens the page. Either way it then edits the block that was zoomed, at the end of its text ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1200-L1220)). On the page, with no zoom, it does nothing.
- Zooming writes nothing to the file: the route names the block by the database's UUID, and no `id::` is written.
- The command palette lists only the `editor-global`, `global-prevent-default` and `global-non-editing-only` groups ([`command_palette.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/command_palette.cljs#L20-L27)), so the zoom keys are not in it.

The site's outline script zooms on a bullet click through a `#zoom/<id>` address, where the id is the block's `id::` or its path of positions, such as `1.2`. It moves the block's element into a new `<div class="lsg-zoom">` above the page and puts it back on unzoom. In the live view that breaks the next redraw: the live view patches blocks by their path in `main > ul.outline`, and finds blocks for the editor and the selection there too. A check with the stand-in Neovim showed the zoomed view keeping old text after a block was added above it.

## Goals / Non-Goals

**Goals:**

- The zoom keys in the block editor, as Logseq does.
- A zoom, by key, bullet click, breadcrumb or Back, that survives each redraw and keeps following the same block.

**Non-Goals:**

- The keys with nothing edited. Logseq doesn't act on them then.
- `Enter` on the zoomed block adding a child, as Logseq does; see the decision below.
- The palette. Logseq's palette leaves the zoom keys out; the issue asked for them there, and this change follows Logseq.
- Keeping Neovim zoomed into the same block: [Issue #2391](https://github.com/codekiln/logseq-gardener/issues/2391).
- The published site's zoom, which has no redraw.

## Decisions

### The live view zooms in place, and the site's script hands it the address

In the live view, a zoom marks the zoomed block `lsg-zoom-root`, marks each block above it `lsg-zoom-above`, sets `data-lsg-live-zoom` on `<main>`, and puts a breadcrumb before the outline. CSS hides the page's other elements, every block outside the zoomed one, and the rows of the blocks above it, and takes away their indent. No element moves, so patches, the editor, the selection and `beside` find blocks as before. The zoomed block and the blocks above it open in the browser, marked `data-lsg-revealed` as Neovim's cursor marks them, so the fold keys still read the fold the file holds. The zoomed block shows its children even when it is folded, as Logseq and `:Lsg zoom` do.

The live view keeps its own address, `#live-zoom/<id>`, which the outline script doesn't read. A bullet click still sets the site's `#zoom/<id>`; the live view's `hashchange` listener, added in the capture phase so it runs first, stops the event before the outline script sees it, zooms, and rewrites the address to `#live-zoom/<id>`. A page opened at a `#zoom/` address, such as a link from the published site, opens zoomed the same way. Back, Forward and the breadcrumb's links go through the same listener.

Alternative: a hook in the outline script that hands it the zoom. Every published page loads that script, and the hook pushed it over its size budget in `parity:budgets` for a feature only the live view uses.

Alternative: change the site's zoom to work in place for every page. The site's sidebar and its tests rely on `.lsg-zoom`, and the published site has no redraw, so that change buys nothing there.

### The zoom follows its block, not its position

Logseq names the zoomed block by UUID and writes no `id::`, so the live view doesn't write one either. Before a redraw, the live view notes the zoomed element and its path. After it, the zoom keeps the element when it is still there; otherwise it takes the element that replaced it, pairing the replaced block's blocks in order as the selection does; after a whole redraw it takes the block at the old path. The address then names the block's new path with `history.replaceState`, so it adds no history entry. When the block is gone, the view shows the whole page.

Alternative: write an `id::` to the file on zoom. It changes the file, which Logseq doesn't do, and it would be an edit in Neovim's undo history for a view change.

### A block with an `id::` is named by its id

The outline script names a block with an `id::` by its UUID, and a path names the others. The live view uses the same names, so a zoom into a block with an `id::` keeps its address however the page changes, and Back returns to it.

### The editor never opens outside the zoom

`Up` on the zoomed block's first row stays in the zoom, as the blocks outside it are not shown. When an edit opens the editor on a block outside the zoom, such as the block `Enter` adds after the zoomed block, the view zooms out to the nearest block that holds both, without a history entry. `Tab`, `Shift+Tab` and the move keys on the zoomed block keep the zoom on it.

Logseq 0.10.15 adds the block as the zoomed block's first child instead (`block-self-alone-when-insert?` in [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L457-L462)). That needs the server's split to know about the zoom, so it is left to a follow-up issue.

### Leaving a zoom folds its blocks again

The zoom opens the zoomed block and the blocks above it in the browser. When the zoom leaves a block the file folds, the view folds it again, as Logseq shows it.

### The keys add a history entry, as Logseq's route change does

`Mod+.` and `Mod+,` call `history.pushState` with the new address and zoom at once, so Back returns to the earlier zoom. Zooming in keeps the editor open at the caret: nothing moves, so nothing needs saving. Zooming out, when the editor is on the zoomed block, moves the caret to the end of its text. When the editor is on a block inside it, the editor sends its text and opens on the zoomed block at the end, as `zoom-out!` edits the zoomed block.

### Select all stays inside the zoom

`Mod+Shift+A` selects the shown blocks, and blocks outside a zoom are not shown, so it selects only the zoomed block and its children.

## Risks / Trade-offs

- [The address after a whole-page redraw is found by path, so a change that moves the zoomed block and replaces the whole page can zoom into its neighbour] → A whole redraw happens only when a plugin asks for one or the page changes shape a lot; the zoom then follows the block at the same place, which the person can see and leave with `Mod+,`.
- [Back to a zoom named by a path can reach another block after Neovim added a block above it, since only the current history entry's address follows the block] → A block with an `id::` keeps its name; for the others the view zooms into the block now at that place, or shows the page when there is none.
- [Sibling workers change the same key handlers] → The zoom is its own block of code beside the other keys, so a merge keeps both sides.
