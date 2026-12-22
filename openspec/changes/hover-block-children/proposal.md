## Why

In Logseq 0.10.15, resting the pointer on a block reference shows the block's page and parent blocks, then the block with its children ([block.cljs#L929-L940](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L929-L940)). `K` on a block reference in `lsg` shows the page, the parent blocks and the block's own lines, and leaves out its children, so a reader can't see what a referenced outline holds without opening it. [Issue #1348](https://github.com/codekiln/logseq-gardener/issues/1348) tracks the gap.

## What Changes

- The hover on a block reference or a block embed lists the first line of each block under the referenced block, as a nested list, between the block's text and its reference count.
- A collapsed block's children stay out of the list, as in Logseq's preview.
- The list stops after 10 blocks and then says how many more there are, so the hover stays readable for a long outline.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: the hover on a block reference also shows the block's children.

## Impact

- `crates/logseq-gardener-sdk/src/index/hover.rs`: `BlockSummary` gains the children and the count of those left out.
- Every editor that shows `lsg lsp`'s hover, Neovim's `K` included, shows the children with no client change.
