## Why

In a Logseq graph buffer, `o` or Enter at the end of a block's first line opens the new block right below that line, above the block's property lines such as `id:: …` and `collapsed:: true`. When Logseq next reads the file, those property lines belong to the new block, so a block reference to the old block breaks. Logseq's own Enter keeps `id::` and `collapsed::` on the old block. codekiln found this bug while fixing [Issue #1224 · o and Enter on a block with children make the new block the parent of those children](https://github.com/codekiln/logseq-gardener/issues/1224), and [Issue #1225 · o and Enter on a block's first line put the new block above the block's properties](https://github.com/codekiln/logseq-gardener/issues/1225) tracks it.

## What Changes

- `o` on any line of a block that has lines below its first line, such as properties, opens the new block after the block's last line, before its first child. The new block goes at the level [Issue #1224](https://github.com/codekiln/logseq-gardener/issues/1224) set: the first child when the block has children, and the next sibling otherwise.
- Enter at the end of such a block's first line does the same.
- Enter inside the first line still splits the block, and Enter at the end of a property line still adds a line to the block.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: the requirement "Outline editing keys in a Logseq graph buffer" says where `o` and Enter put a new block when the block has lines below its first line.

## Impact

- `lua/lsg/outline.lua`: buffer-local mappings of `o` in normal mode and Enter in insert mode.
- `tests/nvim/outline.lua` and `tests/nvim/lazyvim.lua`: checks for `o` and Enter on a block with properties, the latter through blink.cmp's Enter.
- `logseq-gardener-docs`: a journal entry.
