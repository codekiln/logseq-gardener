## 1. Server

- [x] 1.1 Plan a checkbox click for one block and for a range in `crates/logseq-gardener-sdk/src/index/task_markers.rs`
- [x] 1.2 Serve `lsg.toggleTaskDone` in `crates/logseq-gardener-lsp/src/features/commands.rs`
- [x] 1.3 Add `tests/lsp_task_done.rs`

## 2. Neovim plugin

- [x] 2.1 Add `:Lsg done` and the default key `\d`, in normal and visual mode
- [x] 2.2 Check `:Lsg done` in `mise run lsp:nvim-check`, and add `done` to the subcommands `tests/nvim/defaults.lua` expects
- [x] 2.3 Mark a task done and undone in LazyVim on a copy of a garden codekiln keeps

## 3. Documentation

- [x] 3.1 Mark the checkbox row Works on `lsg/Ref/Logseq-Desktop-in-Neovim/Tasks` and remove its gap
- [x] 3.2 List `\d` on the Neovim Cheat Sheet and in `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`
- [x] 3.3 Use `\d` to finish a task in book lesson 08
