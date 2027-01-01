## Why

In the live view, a person who selects every block of a page and presses Backspace, or who empties the buffer in Neovim with `ggdG`, sees the old blocks stay in the browser beside the notice "This change shows after you save the page: the file is not a page of the prepared site." They can't see or edit the empty page until they save. Logseq 0.10.15 shows an empty page as one block to click into, so the person can start writing again. [Issue #2341](https://github.com/codekiln/logseq-gardener/issues/2341) asks for the same, as part of the live editor epic in [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The live view draws a page whose buffer holds only whitespace as a page with one empty block, with Logseq's "Click here to edit..." hint, instead of keeping the old blocks and waiting for a save.
- Clicking that block opens the block editor. What the person types there, and each outline key, writes the page's first block to the buffer, as it would on any other block.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: adds drawing and editing a page whose buffer holds no blocks.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/site.rs`: render an empty buffer as one empty block.
- `crates/logseq-gardener-lsp/src/features/live/blocks.rs` and `mod.rs`: read an empty buffer as one empty block when the browser asks for a block's text, asks for completion or sends an edit.
- `crates/logseq-gardener-lsp/src/features/live/live.css`: the hint.
- Docs: the live view How-To and the block editing row of the Logseq Desktop in Neovim audit.
