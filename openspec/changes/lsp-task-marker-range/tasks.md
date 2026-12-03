## 1. SDK

- [x] 1.1 Plan the next task states of the blocks of a range in `index/task_markers.rs`

## 2. Server

- [x] 2.1 Read `range` in the argument of `lsg.cycleTask` in `features/commands.rs`
- [x] 2.2 Send the edits of a range in one `workspace/applyEdit`, and warn about the blocks left for a clock line

## 3. End-to-end tests

- [x] 3.1 Extend `tests/lsp_task_markers.rs`: a range in an open buffer with UTF-16 positions, a range in a closed file, a garden that tracks time and the ranges that are refused

## 4. Neovim and documentation

- [x] 4.1 Give `:LsgTask` a line range and add a visual-mode key in `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to run `:LsgTask` with a range
- [x] 4.3 Describe the `range` argument in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.4 Record what Neovim showed with codekiln's configuration and the request time in `design.md` and in the PR
