**Decision:** The browser's script draws Logseq's block menu on a right-click of a bullet, and Logseq's selection menu on a right-click while blocks are selected. Each item runs a request the view already has: the selection's cut, removal and copy, the fold request with `lines`, and the edit request's `cycle`. The edit request takes new actions for the rest: `reference`, `references` and `embeds`, which write missing `id::` lines and answer with the text to copy, `number-list` and `card`. The menu's items sit in one list in `live.js`, so [Issue #2332](https://github.com/codekiln/logseq-gardener/issues/2332) can add plugin items to it.

## Context

Logseq 0.10.15 draws two menus in [`content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L32-L108):

- `block-context-menu-content`, on a right-click of a bullet. Logseq first makes that block the only selected block. Its items: a row of background colors, a row of headings, Open in sidebar, Copy block ref, Copy block embed, Copy block URL (desktop app only), Copy as, Cut, Delete, Make a Template, Make a Flashcard (Preview Card on a card), Toggle number list, Expand all, Collapse all, the plugins' items, and two developer items.
- `custom-context-menu-content`, on any other right-click while blocks are selected. Its items: the color and heading rows, Cut, Delete, Copy, Copy as, Copy block ref, Copy block embed, Make a Flashcard, Toggle number list, Rotate the TODO state, Expand all and Collapse all.

The handlers, in [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs) and [`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L780-L807):

- `copy-block-ref!` writes the block's `id::` when it has none and copies `((id))`, or `{{embed ((id))}}` for an embed. `copy-block-refs` copies one `- ((id))` line per selected block, indented by level, with a blank line between them, and `copy-block-embeds` one `{{embed ((id))}}` per block. `lsg lsp` already writes this text for Neovim in `BlockReferences`.
- `expand-all!` opens the block and every closed block under it; `collapse-all!` closes the block and every open block under it. The selection's versions do the same for each selected block.
- `make-block-a-card!` and `batch-make-cards!` add ` #card` to the end of the block's first line and leave a block that is already a card.
- `:editor/toggle-own-number-list` removes `logseq.order-list-type:: number` from every block when any has it, and otherwise writes it on every block, as `lsg.toggleNumberList` does.

The live view already has: the selection with its cut, copy and removal ([Issue #2273](https://github.com/codekiln/logseq-gardener/issues/2273)), the fold request with `lines` ([PR #2336](https://github.com/codekiln/logseq-gardener/pull/2336)), the edit request's `cycle` for the selection, and the completion menu's styles. The site's right sidebar opens a block when the person Shift-clicks its bullet.

## Goals / Non-Goals

**Goals:**

- A Logseq user finds the block menu where Logseq has it, with Logseq's labels and order, and every item writes the same text to Neovim's buffer that Logseq writes to the file.
- Each item is one request, so one undo step in Neovim.
- The menu is ready for plugin items.

**Non-Goals:**

- The background color and heading rows. Each writes a block property the view can already send, but each needs a row of swatches or choices that the completion menu's styles don't draw. They can follow in their own issue.
- Copy as, which opens Logseq's export dialog, and Make a Template, which asks for a name in the menu. Each is a dialog of its own.

## Decisions

### Follow Logseq's items and order, and leave out what the view can't do

The menu keeps Logseq's order and English labels, including "Delete selected blocks" for Delete and "Rotate the TODO state". It leaves out Copy block URL, which Logseq shows only in its desktop app, where the link opens the app; Preview Card, since the view has no card review; and the developer items, as the issue asks. Logseq shows Make a Flashcard only when `:feature/enable-flashcards?` is on, which is its default; the view shows it always, and `lsg lsp` leaves a block that is already a card as it is, so choosing it there changes nothing.

### Open in sidebar when the page has the right sidebar

The live view serves the site's shell, whose right sidebar shows a block when the person Shift-clicks its bullet. The item sends the bullet that Shift-click, so the sidebar shows the block as it would for the person's own Shift-click. On a page without the sidebar's toggle, or on a narrow window where the sidebar never opens, the item is left out.

### A right-click on a bullet selects the block first

As in Logseq, the block becomes the only selected block, and the items act on the selection. Cut, Delete and Copy then run the selection's own code, and the menu shows the selection's keys beside them. A right-click away from a bullet with no selection, or on a block of an embed, keeps the browser's menu.

### New edit actions, each on a list of blocks

The edit request already takes `lines` for the other selected blocks with `remove` and `cycle`. The new actions take it the same way:

- `reference`, `references` and `embeds` read each block's id from the buffer, give a block without one a new id, write every new `id::` line in one edit, and answer with `text`, the clipboard's text, built by `BlockReferences` as `lsg.blockReference` builds it. The block menu sends `reference` and copies `((id))`, as Logseq's `copy-block-ref!` does; the selection menu sends `references` and copies Logseq's outline of `- ((id))` lines, even for one selected block, as `copy-block-refs` does. When every block already has an id, the answer comes at once with no edit. The browser starts the clipboard write while the click is still being handled, with a promise of the text, as the selection's copy does for Safari.
- `number-list` toggles the numbered list on the blocks as `lsg.toggleNumberList` does for a range, with the same rule: any numbered block turns the list off for all.
- `card` adds ` #card` to the end of the first line of each block that doesn't name the `card` page, by `#card`, `[[card]]` or a `tags::` value. A block whose first line is empty becomes `- #card`, where Logseq writes a space before the tag; both draw the same.

A separate request for each was considered and rejected: the edit request already carries the version check, the pending-edit bookkeeping and the redraw, and the new actions need all three.

### Expand all and Collapse all reuse the fold request

The browser gathers the block and the blocks of the page's own outline under it, or under each selected block: for Collapse all the open ones with children, for Expand all the closed ones, reading a block the view opened around Neovim's cursor as closed, as the fold keys do. It sends them in one fold request with `lines`.

### Show a key only where it does the same thing

Logseq shows `Mod+Down` beside Expand all and `Mod+Up` beside Collapse all, although those keys open or close only the selected blocks, not the blocks under them. The view shows a key only beside an item the key repeats: Cut, Delete selected blocks, Copy, Rotate the TODO state, and Shift+click beside Open in sidebar. A learner who reads a key in the menu can then trust it.

### Make a Flashcard shows after a save

The live view redraws a page that holds flashcards only when it is saved, and says so above the page, because the site's card review reads the saved cards. After Make a Flashcard, the card shows once the person saves in Neovim, and the page's next edits wait for that save too. Redrawing such a page live belongs to the card review, not to the menu.

### The menu's items are one list

`live.js` builds each menu from a list of items, each with a label, an optional key and a function that runs it, separated where Logseq draws a line. [Issue #2332](https://github.com/codekiln/logseq-gardener/issues/2332) adds the plugins' items to the end of the block menu's list, where Logseq draws them.

### Logseq parity rule

The menu edits blocks of a page the view already shows and decides no page that `lsg` knows, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply. `#card` names the `card` page, which Logseq creates in every graph and `lsg` already knows.

## Risks / Trade-offs

- [The `references` answer reads ids from the index's copy of the page.] → The request checks that the browser names the page's latest version, and `id_line_edit` refuses a block whose first line changed, so a stale index answers `stale` instead of a wrong id.
- [A browser that refuses the clipboard write leaves the new `id::` lines written.] → Logseq also writes the ids before it copies. The view reports the refusal beside the block, as the selection's copy does.

## Migration Plan

No migration. The edit request's other actions don't change.
