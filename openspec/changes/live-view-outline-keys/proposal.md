## Why

The live view lets a person change the text of a block that already exists, and nothing more: Enter sends the text and closes the editor. To write in the browser the way Logseq writes, a person needs Enter to start the next block and Tab and Shift+Tab to place it in the outline ([Issue #2167](https://github.com/codekiln/logseq-gardener/issues/2167), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Once Enter makes a block, it can no longer be the key that sends the text, so the view needs a new rule for when an edit is sent.

## What Changes

- In the live view's block editor, Enter splits the block at the cursor and opens the editor on the new block, as Logseq 0.10.15 does. Under an expanded block with children, the new block becomes the first child; otherwise it follows the block and its children.
- Tab indents the block, with its children, under the block above it; Shift+Tab outdents it. The editor stays open on the block, with the cursor where it was.
- Escape and a click elsewhere now keep the text, as Logseq saves when you leave a block. **BREAKING**: Escape no longer throws away what was typed; `u` in Neovim undoes it.
- Each of these reaches the Neovim buffer as one unsaved edit, confirmed by Neovim's next change as text edits already are.
- `lsg lsp` reads `:editor/logical-outdenting?` from `logseq/config.edn`, so Shift+Tab in the browser moves a block as the Neovim key does.
- The How To for the live view, the audit row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: the block editor's keys change (Escape keeps the text, Enter splits), and a new requirement adds blocks and moves them with Tab and Shift+Tab.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`blocks.rs`, `mod.rs`, `http.rs`, `live.js`).
- `crates/logseq-gardener-sdk/src/garden_settings.rs` for `:editor/logical-outdenting?`.
- `tests/lsp_live_view.rs`.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.
