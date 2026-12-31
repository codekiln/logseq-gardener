## Why

The live view's block editor can split a block with Enter and move it with Tab and Shift+Tab, but it can't undo a split or clear an empty block: Backspace and Delete only change text ([Issue #2191](https://github.com/codekiln/logseq-gardener/issues/2191), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). A person who presses Enter by mistake has to go back to Neovim to fix it.

## What Changes

- Backspace at the start of a block joins the block to the end of the block shown above it, and the editor opens on the joined block with the cursor at the join, as Logseq 0.10.15 does. On an empty block, this removes the block.
- Delete at the end of a block joins the next block to it: its first child when it is expanded and has children, and the block after it at the same level otherwise.
- A joined block's children move with it, and the joined block keeps an `id::` that another block's reference needs, following Logseq's rules for which join it allows.
- Each join reaches the Neovim buffer as one unsaved edit, confirmed by Neovim's next change as the other block edits are.
- The How To for the live view, the audit row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement adds joining and removing blocks with Backspace and Delete in the block editor.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`blocks.rs`, `mod.rs`, `http.rs`, `check.rs`, `live.js`).
- `tests/lsp_live_view.rs`.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.
