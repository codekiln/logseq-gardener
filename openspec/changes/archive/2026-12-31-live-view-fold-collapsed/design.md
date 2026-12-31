## Decision

A click on the arrow of a block in the page's own outline folds the block in the browser at once, as it does today, and posts `{source, line, version, collapsed}` to the new route `POST /_lsg/live/fold`. `lsg lsp` reads the block's own lines from the buffer of the editor that made that version, adds `collapsed:: true` after the block's properties or removes the `collapsed::` line, and sends the result through the same path as a text edit from the browser: `workspace/applyEdit` with the buffer's version, settled by Neovim's next change as `landed`, `stale`, `refused` or `timeout`. A page that no editor has open answers `closed`, and the browser keeps its own fold without a message. Nothing here waits on codekiln.

## Context

The live view already edits a block's own lines from the browser: `POST /_lsg/live/edit` names the block by its first line and the page version the browser shows, the main loop checks that version, replaces the block's own lines with `workspace/applyEdit`, and settles the edit when Neovim's next change shows whether the block holds the new text (`crates/logseq-gardener-lsp/src/features/live/mod.rs`). The browser's arrow comes from the site's `outline.js`, which folds a block by closing its `<details>` or adding the class `folded`, in the browser only.

Neovim's fold keys write `collapsed::` from Lua in `lua/lsg/fold.lua`: a closed fold gets `collapsed:: true` after the block's last property line, and an open fold loses its `collapsed::` line.

Logseq 0.10.15 writes `:block/collapsed? true` when the arrow collapses a block with children and `false` when it expands one; the file then holds `collapsed:: true` or no `collapsed::` line ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3482-L3508)).

## Goals / Non-Goals

**Goals:**

- A fold set in the browser is the fold Logseq and Neovim show next time, once the person saves the buffer.
- The edit is built in `lsg lsp`, so any editor that answers `workspace/applyEdit` gets it, as `.claude/rules/logseq-to-lazyvim.md` asks for an action that writes to the file.
- The person sees why a fold did not reach the buffer, as for a text edit.

**Non-Goals:**

- Moving Neovim's fold keys onto the server's edit. That can be its own issue.
- Closing or opening Neovim's own fold when the browser writes `collapsed::`. Neovim closes the blocks with `collapsed:: true` when it reads the page, as today.
- `mod+up` and `mod+down`, and folding every block at once. They can follow once the browser has keys for blocks.
- Writing the folds the view opens by itself around Neovim's cursor.

## Decisions

### Only a click on the arrow writes

The view opens the collapsed blocks around Neovim's cursor so the cursor's block can show, and those stay in the browser, as `lua/lsg/fold.lua` leaves a fold that Vim opens by itself. Only the arrow's click handler sends a fold request. Logseq 0.10.15 writes `collapsed::` on a click on the arrow, a shortcut or a menu item, and not when its search opens a block.

### Fold in the browser first, then write

The arrow folds the block before the request goes out, so the click feels as quick as today. When the edit lands, the redraw from Neovim's change draws the block with the fold the file now holds, which is the fold the person chose. When it does not land, the browser says why beside the block, as for a text edit, and the next redraw draws the file's fold again.

Alternative considered: wait for the edit and let the redraw fold the block. Rejected: a fold is a common, quick action, and the redraw would add a visible pause to each click.

### The browser listens before `outline.js` toggles

`live.js` listens for clicks on the document in the capture phase, so it reads the block's fold before `outline.js` toggles it, and sends `collapsed` as the opposite of what it read. Reading the fold after the toggle would depend on which script added its listener first.

### A separate route that reuses the edit path

`POST /_lsg/live/fold` takes `collapsed` in place of `content`. The main loop reads the block's own text from the buffer, builds the new text with `collapsed:: true` added or removed, and passes it to the same function as a text edit, so the version checks, the pending edit and its settling are shared. When the block already has the fold the browser asks for, the main loop answers `landed` at once, since Neovim would send no change to settle it.

Alternative considered: let the browser fetch the block's text, add the line itself and send a text edit. Rejected: the edit would live in the browser's script, and another editor of the page, such as a later web editor, would have to rebuild it.

### Where the line goes

`collapsed:: true` goes after the block's last property line, the first line under the bullet when the block has no properties, as `lua/lsg/fold.lua` writes it. An existing `collapsed::` line with another value, such as `collapsed:: false`, becomes `collapsed:: true`. Expanding removes the `collapsed::` line among the block's properties.

### Logseq parity rule

This decides no page that `lsg` knows: it changes a property of a block on a page the view already shows, so the page cases of `.claude/rules/logseq-parity.md` do not apply.

## Risks / Trade-offs

- [The browser folds a block that holds Neovim's cursor block; the view then opens it again to show the cursor's block.] → The file still gets `collapsed:: true`, which is what the click asked for, and Neovim's cursor decides what the browser shows, as it does today.
- [Neovim's own fold stays open after the browser writes `collapsed:: true`, so a later `zR` or `zM` in Neovim rewrites the line from Neovim's folds.] → Neovim's fold keys act on the folds the person sees in Neovim; closing Neovim's fold from the browser can follow in its own issue.
- [A fold on a page no editor has open stays in the browser.] → The issue asks for that; writing the file on disk is a separate decision about edits without an editor.

## Migration Plan

No migration. The route is new, and a browser page from an older `lsg` keeps folding in the browser only.
