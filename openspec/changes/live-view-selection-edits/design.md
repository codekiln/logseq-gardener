## Context

The live view keeps a block selection in the browser ([Issue #2272](https://github.com/codekiln/logseq-gardener/issues/2272)): a list of the outline's block elements in page order, which Backspace removes with one `remove` edit that names every selected line. The block editor already sends Tab, Shift+Tab and the move keys for the one block it edits, as the `indent`, `outdent`, `move-up` and `move-down` actions of `/_lsg/live/edit`. On the server, `blocks::indent_outdent` already takes a range of lines, because Neovim's `lsg.indentBlocks` indents a visual selection with it. `blocks::move_block` moves only one block.

Logseq 0.10.15 sends the selection to the same outliner functions that move one block:

- Tab and Shift+Tab run `on-tab`, which passes the selected blocks to `indent-outdent-blocks` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1765-L1773), [`core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L802-L853)). It moves the top-level selected blocks and refuses a selection whose blocks are not next to each other.
- The move keys run `move-up-down`, which passes the selected blocks to `move-blocks-up-down` ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1731-L1755), [`core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L760-L800)).
- `Mod+C` runs `copy-selection-blocks`, which exports the top-level selected blocks with their children as Markdown and removes their `id::` properties ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L979-L1014)). `Mod+X` copies the same way and then deletes the blocks as Backspace does ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1079-L1100), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3131-L3138)).

## Goals / Non-Goals

**Goals:**

- Tab, Shift+Tab, the move keys, `Mod+C` and `Mod+X` act on the selection as in Logseq.
- Each change to the page is one `workspace/applyEdit`, so one undo in Neovim or the browser brings everything back.
- The selection stays on the blocks it moved.
- The live view and Neovim move blocks with the same code.

**Non-Goals:**

- Pasting the copied outline back as blocks, which [Issue #2270](https://github.com/codekiln/logseq-gardener/issues/2270) adds.
- Logseq's HTML copy and its internal clipboard of block ids, which keep a pasted block's id when it was cut. The live view copies plain text only.
- `Mod+Shift+C` to copy the selection as text with Logseq's export options, and copying block references (`Mod+E` and the context menu).

## Decisions

### One request names the first and the last selected block

The `indent`, `outdent`, `move-up` and `move-down` actions of `/_lsg/live/edit` take an optional `last`: the line of the last selected block. With `last`, the server ignores `content`, since no block is being edited, and moves the run of blocks from `line` to `last` in the text of the named version. Without it, the actions work as before for the block editor.

The selection is always a run of shown blocks, so its first and last line describe it. The server picks the blocks that move: the first selected block and each following block at its level under the same parent, up to `last`. A selected child goes with its parent. That is what `blocks::indent_outdent` already does for Neovim's visual Tab, and what Logseq's `get-top-level-blocks` gives for a run of blocks.

Alternative: send every selected line, as `remove` does. The server would then have to refuse a list that isn't a run, as Logseq refuses non-consecutive blocks; the browser can't make such a list, so the extra check would test nothing.

### Move a run of blocks with the one-block move

`blocks::move_block` becomes `move_blocks`, which takes the run's first and last line. It treats the run as one block: its first line is the first block's bullet and its end is the end of the last moved block's children. Every case of the one-block move still holds: swap with the block before or after at the same level, or cross into the parent's neighbour. The block editor's move calls it with the same line twice, so both editors keep one rule.

### The answer's line places the selection again

The server answers a landed edit with the new line of the first moved block, as it does for the block editor. The moved lines keep their order and their distances, so the change in that line is the same for every moved block. The browser knows which selected blocks moved: the first and each one after it until a block shallower than the first. It adds the change to their lines and selects the blocks on those lines once the page is drawn at the new version. A selected block after the run didn't move and leaves the selection.

Alternative: find the blocks again by their path, as a redraw from Neovim does. A move changes the paths of the moved blocks, so that would select the blocks that took their places.

### The server writes the copied outline

The browser shows rendered HTML and doesn't hold the page's Markdown, so the block text request `/_lsg/live/block` takes a `lines` list and answers with the outline of those blocks from the named version. The server takes each block with its children, in page order, removes the indentation of the shallowest selected bullet from each line, drops `id::` lines and the blank lines at the end. Logseq's export writes each block again from its parsed tree; copying the lines as written keeps the author's own text, such as a property's spacing, and gives the same outline for a page Logseq wrote.

### Write the clipboard with `navigator.clipboard`

The browser writes the outline with `navigator.clipboard`, which the live view may use because it is served from `localhost`. The text arrives after a request, so the browser's `copy` event, which must set its data at once, can't carry it. Safari allows a clipboard write only during the key press, so the browser starts the write in the key's handler with a `ClipboardItem` that holds a promise of the text, and the request fills the promise; a browser without `ClipboardItem` calls `writeText` once the text arrives. The browser test runs in Chromium. When the write is refused, the browser shows the reason beside the first selected block and `Mod+X` removes nothing, so no block is lost.

### Cut is copy, then the existing delete

`Mod+X` copies and then runs the same removal as Backspace, in the same queued step, so a key pressed meanwhile can't change what it removes. The removal already takes the selection in one edit and opens the editor on the block above.

## Risks / Trade-offs

- [The person changes the page in Neovim after selecting, then presses Tab] → The request names the shown version and the server refuses it as `stale`; the browser reports it beside the first selected block and keeps the selection, as a stale delete does.
- [A selection that runs from a child out to its parent's next sibling] → Only the blocks at the first block's level move, as Neovim's visual Tab does, and the blocks that didn't move leave the selection. Logseq refuses this selection for Tab; the live view moves what it can, which one undo reverses.
- [A browser that refuses clipboard access] → `Mod+C` reports the refusal, and `Mod+X` leaves the blocks in place.
