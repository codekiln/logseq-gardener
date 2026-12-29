## Why

Logseq 0.10.15's `((` menu leaves out the block being edited and every parent block above it, whether or not they write an `id::` ([`get-matched-blocks` in editor.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1655-L1668)), so a block never refers to itself or to a block that holds it. lsg leaves out only the block under the cursor, and only when that block writes no id, so a person can pick a reference that points at the block they are typing in or at one of its parents, as [Issue #1643 · Leave the block you type in and its parent blocks out of the (( menu, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1643) reports.

## What Changes

- `((` completion leaves out the block that holds the cursor and each of its parent blocks, with an id or without one.
- Blocks elsewhere on the page, such as a sibling and a sibling's child, are still offered.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the requirement "Block candidates" leaves out the block that holds the cursor and its parent blocks, with or without an id.

## Impact

- `crates/logseq-gardener-sdk/src/index/mod.rs`: each bullet keeps the start of its parent block.
- `crates/logseq-gardener-sdk/src/index/completion.rs`: block candidates skip the cursor's block and its parents.
- `tests/lsp_completion.rs`: a test for the new scenario.
- The Block References and Embeds page of the Logseq-Desktop-in-Neovim audit.
