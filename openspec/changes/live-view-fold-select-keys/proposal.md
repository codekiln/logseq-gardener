## Why

In Logseq, `Mod+;` (Command on macOS, Control elsewhere) folds a block's children when they are open and opens them when they are folded, and `Alt+Up` and `Alt+Down` select the block above or below ([Issue #2386](https://github.com/codekiln/logseq-gardener/issues/2386), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). The live view already folds with `Mod+Up` and `Mod+Down` and selects with `Shift+Up` and `Shift+Down`, so a person who knows Logseq's keys still reaches for these and gets nothing. Both keys reuse what the view already has: the fold request and the selection.

## What Changes

- In the live view, `Mod+;` in the block editor folds the edited block when it is open and has children, and opens it when it is folded, with the text typed so far, in one edit.
- On selected blocks, `Mod+;` opens every selected block when the first one is folded, and otherwise folds every selected block that has children, in one edit. The blocks stay selected.
- `Alt+Up` and `Alt+Down` in the block editor send the text and select the block, wherever the caret is. With blocks selected, they grow or shrink the selection as `Shift+Up` and `Shift+Down` do.
- The command palette lists the keys under Logseq's names, "Toggle expand/collapse", "Select block above" and "Select block below".
- The How To for the live view, the audit rows for folding and selecting, and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement for `Mod+;`, and a new requirement for `Alt+Up` and `Alt+Down`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`: the keys in the block editor and in the document's key handlers, and three palette commands. No server change.
- The browser checks `mise run live:fold-keys-browser-test` and `mise run live:select-browser-test`, which CI already runs.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
