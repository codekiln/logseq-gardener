## Why

In a Logseq graph buffer, `o` or Enter on a block that has children writes the new block at that block's level, between the block and its children, so the children become the new block's children. Tab on the new block then moves all of them. Logseq starts the new block as the first child instead. codekiln met this on 2026-12-19 while adding a block in the middle of a page: [Issue #1224 · o and Enter on a block with children make the new block the parent of those children](https://github.com/codekiln/logseq-gardener/issues/1224).

## What Changes

- `o`, `O` and Enter that open a new block between a block and its first child write the new block at the child's level, so it becomes the first child, as Logseq 0.10.15's Enter does.
- `o` on a closed fold opens the new block after the fold, at the folded block's level, as Logseq's Enter does on a collapsed block. Neovim used to give the new block the indent of the fold's last child.
- `<C-d>` right after `o` outdents the new block to its parent's level. The new block is then the parent's next sibling, and the parent's children become its children, as every new block did before this change. Tab on the new block does nothing, as in Logseq, because a first child has no block above it at its level to go under.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: the requirement "Outline editing keys in a Logseq graph buffer" says where a new block from Enter, `o` and `O` goes when the block above has children.

## Impact

- `lua/lsg/outline.lua`: an `indentexpr` that Neovim calls when it opens a line.
- `tests/nvim/outline.lua`: checks for `o` and Enter on a block with children and on a closed fold.
- `logseq-gardener-docs`: a journal entry.
