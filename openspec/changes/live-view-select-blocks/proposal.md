## Why

In Logseq, Escape leaves a block's editor with the block selected, and Shift+Up and Shift+Down grow the selection to the blocks around it, so a person can delete a run of blocks without leaving the keyboard. In the live view, Escape only closes the editor, and the only way to remove a block is to empty it and join it to the one above, one block at a time. [Issue #2272](https://github.com/codekiln/logseq-gardener/issues/2272) asks for Logseq's block selection, as part of the live editor epic in [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- Escape in the block editor saves the text, closes the editor and selects the block. Shift+Up on the editor's first line and Shift+Down on its last line do the same.
- With blocks selected, Shift+Up and Shift+Down extend the selection to the shown block above or below, or shrink it when pressed the other way. Shift+click selects every shown block between the block the selection started from and the clicked one.
- Enter opens the last selected block in the editor, with the cursor at the end.
- Backspace or Delete removes the selected blocks with their children in one edit, which Neovim records as one undo step, and then opens the editor at the end of the block before them.
- Escape, or a click that isn't a Shift+click, clears the selection.
- The selection keeps its blocks when Neovim's changes redraw the page.
- The live view's edit request takes a list of lines for its `remove` action, so one request removes several blocks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: adds selecting blocks in the browser and deleting the selection.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js` and `live.css`: the selection, its keys and its look.
- `crates/logseq-gardener-lsp/src/features/live/http.rs`, `mod.rs` and `blocks.rs`: the `lines` of a `remove` edit.
- Docs: the block selection rows of the Logseq Desktop in Neovim audit, the live view How-To and lesson 11 of the book.
