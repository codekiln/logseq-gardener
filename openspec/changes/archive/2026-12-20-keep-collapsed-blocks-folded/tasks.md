## 1. Fold collapsed blocks

- [x] 1.1 Close the fold of each block that has a `collapsed:: true` line once `vim.lsp.foldexpr()` returns folds for the buffer's current version, on attach, after `BufReadPost` and in a window's first `BufWinEnter`, in `lua/lsg/fold.lua`
- [x] 1.2 Set the fold options again on `FileType`, only when they differ, and set `foldlevel` once per window, in `lua/lsg/display.lua`
- [x] 1.3 Clear the buffer's fold autocommands before the client attaches again

## 2. Check it

- [x] 2.1 Add a stand-in for LazyVim's Tree-sitter `FileType` fold setting to `mise run nvim:lazyvim-check`
- [x] 2.2 Check in `tests/nvim/lazyvim.lua` that a page opens with its collapsed block folded and folds it again after `:checktime` reads it again, and that the check fails without the fix
- [x] 2.3 Reproduce codekiln's report with a copy of their Neovim config on a copy of their journal, in Neovim running in a terminal, and check that the fix folds the block there

## 3. Document it

- [x] 3.1 Say on `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` that a page opens with its collapsed blocks folded and folds them again after another program saves it
