## 1. Server

- [x] 1.1 Share the `((` menu's word matching and shown block text through `BlockQuery` and `shown_block_text`
- [x] 1.2 Add `GardenIndex::search_blocks` with the current page first and a limit of 100, with SDK tests
- [x] 1.3 Add `lsg.searchBlocks` to `lsg lsp`, with end-to-end tests in `tests/lsp_search_blocks.rs`

## 2. Neovim plugin

- [x] 2.1 Add `lua/lsg/blocks.lua`: the live snacks.nvim picker and the `vim.ui.select` fallback
- [x] 2.2 Add `:Lsg blocks`, the `blocks` key `<localleader>k` and its which-key name
- [x] 2.3 Add `tests/nvim/blocks.lua` to `lsp:nvim-check` and `tests/nvim/block_search.lua` to `nvim:lazyvim-check`

## 3. Docs

- [x] 3.1 Update the Search audit row, the Neovim Cheat Sheet, the How-To tables and add `lsg/Keymap/Backslash-k`
- [x] 3.2 Regenerate `doc/lsg.txt` with `mise run nvim:help`
- [x] 3.3 List `\k` under Outside the Book until [Issue #1874 · Help readers learn `\k` block search in book lesson 04](https://github.com/codekiln/logseq-gardener/issues/1874) adds it to lesson 04
