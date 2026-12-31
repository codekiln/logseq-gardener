## Why

The live view's block editor can add and indent blocks, but not reorder them: a person who wants a block higher up has to go back to Neovim ([Issue #2190](https://github.com/codekiln/logseq-gardener/issues/2190), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Logseq moves a block with `Mod+Shift+Up` and `Mod+Shift+Down`, so a Logseq user expects those keys.

## What Changes

- In the live view's block editor, `Mod+Shift+Up` and `Mod+Shift+Down` on macOS, and `Alt+Shift+Up` and `Alt+Shift+Down` elsewhere, move the block with its children above or below its sibling, as Logseq 0.10.15 does, past the edge of its parent when it is the first or last child.
- Each move reaches the Neovim buffer as one unsaved edit, confirmed as Tab's edit is, and the editor stays open on the moved block.
- The How To for the live view, the audit row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement moves a block up and down from the block editor.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`blocks.rs`, `mod.rs`, `http.rs`, `live.js`).
- `tests/lsp_live_view.rs`.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.
