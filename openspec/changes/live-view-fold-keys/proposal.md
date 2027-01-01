## Why

In Logseq, a person folds and unfolds blocks from the keyboard: `Mod+Up` closes blocks, `Mod+Down` opens them, and `t o` opens or closes every block on the page ([Issue #2329](https://github.com/codekiln/logseq-gardener/issues/2329), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). The live view folds a block only when the person clicks its arrow, so a Logseq user who works from the keyboard has to reach for the mouse or go back to Neovim.

## What Changes

- `Mod+Up` closes the block being edited, or each selected block, and `Mod+Down` opens it, as Logseq 0.10.15's `collapse!` and `expand!` do. With no block edited or selected, `Mod+Up` closes the deepest level of open blocks that have children, and `Mod+Down` opens the shallowest level of closed blocks, one level per press.
- `t o`, outside a text field, opens every closed block of the page when any is closed, and otherwise closes every block that has children, as Logseq's `toggle-open!` does.
- Each key writes `collapsed::` to the Neovim buffer, as a click on a block's arrow does. A key that folds several blocks sends one edit, so Neovim records one undo step, as Logseq saves the folds in one transaction.
- The fold request takes more blocks in a new `lines` field, and the edit request takes `collapse` and `expand` actions for the block being edited, so the typed text and the fold land together.
- The How To for the live view, the folding rows of the Logseq-Desktop-in-Neovim audit and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement folds and unfolds blocks with Logseq's keys, and the fold request takes several blocks.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `blocks.rs` folds several blocks, `http.rs` and `mod.rs` take `lines` on the fold request and `collapse` and `expand` on the edit request, and `live.js` binds the keys.
- Tests: unit tests in `blocks.rs`, `tests/lsp_live_view.rs`, and a browser check, `mise run live:fold-keys-browser-test`, run in CI.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser`, the book's live view lesson and the Outline editing page of the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
