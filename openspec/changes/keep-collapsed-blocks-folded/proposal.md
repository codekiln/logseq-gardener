## Why

In LazyVim, a Logseq page in Neovim did not keep a block with `collapsed:: true` folded, as [Issue #1345 · Fold keys write collapsed:: but don't fold the block, and pages don't open with collapsed blocks folded](https://github.com/codekiln/logseq-gardener/issues/1345) reports. codekiln pressed `zA` on a block of today's journal, and `collapsed:: true` appeared under the block while its children stayed on screen. Logseq shows every block that writes `collapsed:: true` folded, so the page shows only what the reader chose to keep open. Without that, a long journal is hard to read.

## What Changes

- A page opens in LazyVim with each block that writes `collapsed:: true` folded, as it already did in Neovim without LazyVim.
- When Neovim reads a page again, as `:checktime` does after an agent saves it, the page keeps folding by block, and each block that writes `collapsed:: true` folds again.
- A window that shows a page for the first time folds those blocks too.
- Moving between pages in one window keeps the folds the reader opened and closed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: the `fold` setting of "Display defaults in a Logseq graph buffer" closes the folds of blocks that write `collapsed:: true` when the page opens, when Neovim reads the file again, and when a window first shows the page, and keeps folding with `vim.lsp.foldexpr()` after a reread. `mise run nvim:lazyvim-check` checks it.

## Impact

- `lua/lsg/display.lua` and `lua/lsg/fold.lua` in the Neovim plugin.
- `tests/nvim/lazyvim.lua` and `.mise/tasks/nvim/lazyvim-check`.
