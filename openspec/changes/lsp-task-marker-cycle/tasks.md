## 1. SDK

- [x] 1.1 Read `:preferred-workflow` and `:feature/enable-timetracking?` in `garden_settings.rs`
- [x] 1.2 Plan the edit to the next task marker in `index/task_markers.rs`

## 2. Server

- [x] 2.1 Run `lsg.cycleTask` in `features/commands.rs` and list it in `executeCommandProvider`
- [x] 2.2 Share the `workspace/applyEdit` request with `lsg.blockReference`

## 3. End-to-end tests

- [x] 3.1 Add `tests/lsp_task_markers.rs`: both cycles, a heading block, UTF-16 positions, a garden that tracks time and the positions that are refused

## 4. Neovim and documentation

- [x] 4.1 Add the section "Move a block to its next task state" with the `:LsgTask` command to `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to run `:LsgTask`
- [x] 4.3 Describe the command in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.4 Record what Neovim showed with codekiln's configuration and the request time in `design.md` and in the PR
