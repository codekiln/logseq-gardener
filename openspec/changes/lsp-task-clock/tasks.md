## 1. SDK

- [x] 1.1 Read `:logbook/settings {:with-second-support? …}` in `garden_settings.rs`
- [x] 1.2 Plan the logbook edit of a task that starts or ends in the new `index/logbook.rs`
- [x] 1.3 Give each task step a list of edits and take the step's time in `task_markers.rs`, and drop the clock refusal and `clocked`

## 2. Server

- [x] 2.1 Read the local time of day in `clock.rs` and pass it to the index from `lsg.cycleTask`
- [x] 2.2 Send every replacement of each step in one `workspace/applyEdit`, and drop the `clocked` warning

## 3. End-to-end tests

- [x] 3.1 Check in `tests/lsp_task_markers.rs` the cycle in a garden that tracks time, a range with an open clock line, and a garden that writes minutes

## 4. Neovim and documentation

- [x] 4.1 Describe the clock lines in `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Command Line` and `lsg lsp help`
- [x] 4.2 Extend `mise run lsp:nvim-check` to check the open and the closed clock line
- [x] 4.3 Record what Neovim showed and the request time in `design.md` and in the PR
