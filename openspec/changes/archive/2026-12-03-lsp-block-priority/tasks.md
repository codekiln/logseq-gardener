## 1. SDK

- [x] 1.1 Share the function that finds a block's first line of text between `task_markers.rs` and the new `index/priorities.rs`
- [x] 1.2 Plan the priority of one block and of every block of a range in `index/priorities.rs`

## 2. Server

- [x] 2.1 Run `lsg.setPriority` in `features/commands.rs` and list it in `executeCommandProvider`

## 3. End-to-end tests

- [x] 3.1 Add `tests/lsp_priorities.rs`: a closed file, a range in an open buffer with UTF-16 positions, a block that has the priority, another letter, and the positions that are refused

## 4. Neovim and documentation

- [x] 4.1 Add the section "Set a block's priority" with the `:LsgPriority` command to `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to run `:LsgPriority`
- [x] 4.3 Describe the command in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.4 Record what Neovim showed and the request time in `design.md` and in the PR
