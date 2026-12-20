## 1. Check first

- [x] 1.1 Check whether a fold stays closed after `lsg lsp` answers the edit that inserts `collapsed:: true` inside it, and record the result in `design.md` and `experiments/fold-survives-refresh/`

## 2. Write the fold

- [x] 2.1 Add `lua/lsg/fold.lua` with the key wrappers, the wait for a current folding answer and the reconcile step
- [x] 2.2 Attach it from `lua/lsg/display.lua` when `fold` is on

## 3. Check and document

- [x] 3.1 Add `tests/nvim/fold.lua` and run it from `mise run lsp:nvim-check`
- [x] 3.2 Update the Neovim guide, the cheat sheet and the docs journal
- [x] 3.3 Run `mise run lsp:nvim-check` and `mise run nvim:lazyvim-check`, and open the pull request
