## Why

Many Logseq plugins start from "this page", "the block I'm writing in" or "the blocks I selected". Logseq 0.10.15 gives them `logseq.Editor.getCurrentPage`, `getCurrentBlock` and `getSelectedBlocks` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L620-L624)). A live view plugin today gets a block only from the element a menu, a slot or a palette command hands it, and can't ask which blocks a person selected with Escape or Shift+Up. [Issue #2442](https://github.com/codekiln/logseq-gardener/issues/2442) asks for the three calls.

## What Changes

- The live view's plugin host gains `host.currentPage()`, `host.currentBlock()` and `host.selectedBlocks()`, each returning a promise, as Logseq's calls do.
- `host.currentPage()` answers with the page `host.getPage` gives for the page shown, or with the zoomed block's name when the view is zoomed into a block.
- `host.currentBlock()` answers with the name of the block being edited, or the first selected block when none is, or `null`.
- `host.selectedBlocks()` answers with the names of the selected blocks in page order, or `null` when none is selected.
- Block names have the form `host.block(element)` returns, so `host.text`, `host.edit` and the property calls work on them.
- Docs: `lsg/Ref/Plugin-Host-API`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirement `The current page and blocks`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`: tells the host module which block is being edited, which block is zoomed and which blocks are selected.
- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `crates/logseq-gardener-sdk/src/site/host.mjs`: the three calls.
- Tests: `tests/live-host.test.cjs` and the plugin browser test.
- The Plugin Host API reference page.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
