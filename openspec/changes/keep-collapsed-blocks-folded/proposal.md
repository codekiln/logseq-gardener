## Why

Logseq shows each block with a `collapsed:: true` line folded, so a long journal shows only the blocks its writer chose to keep open. In LazyVim, lsg left those blocks open: in [Issue #1345 · Fold keys write collapsed:: but don't fold the block, and pages don't open with collapsed blocks folded](https://github.com/codekiln/logseq-gardener/issues/1345), codekiln pressed `zA` on a block of today's journal, and `collapsed:: true` appeared under the block while its children stayed on screen.

## What Changes

- A page opens in LazyVim with each block with a `collapsed:: true` line folded, as it already did in Neovim without LazyVim.
- When Neovim reads a page again, as `:checktime` does after an agent saves it, the page keeps folding by block, and each block with a `collapsed:: true` line folds again.
- A window that shows a page for the first time folds those blocks too.
- Moving between pages in one window keeps the folds the reader opened and closed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: with the `fold` setting of "Display defaults in a Logseq graph buffer" on, the plugin closes each block with a `collapsed:: true` line when a page opens, after Neovim reads the file again, and in a window that first shows the page. After a reread the plugin keeps folding with `vim.lsp.foldexpr()`. `mise run nvim:lazyvim-check` tests both.

## Impact

- `lua/lsg/display.lua` and `lua/lsg/fold.lua` in the Neovim plugin.
- `tests/nvim/lazyvim.lua` and `.mise/tasks/nvim/lazyvim-check`.
