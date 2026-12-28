## 1. Server

- [ ] 1.1 Plan a marker switch click for one block and for a range in `crates/logseq-gardener-sdk/src/index/task_markers.rs`
- [ ] 1.2 Serve `lsg.switchTask` in `crates/logseq-gardener-lsp/src/features/commands.rs`
- [ ] 1.3 Add `tests/lsp_task_switch.rs`

## 2. Neovim plugin

- [ ] 2.1 Add `:Lsg switch` and the default key `\T`, in normal and visual mode, and move the option test's journal key to `\J`
- [ ] 2.2 Check `:Lsg switch` in `mise run lsp:nvim-check`, and add `switch` to the subcommands `tests/nvim/defaults.lua` expects
- [ ] 2.3 Start a task and put it back in LazyVim on a copy of a garden codekiln keeps

## 3. Documentation

- [ ] 3.1 Mark the marker switch row Works on `lsg/Ref/Logseq-Desktop-in-Neovim/Tasks` and remove its gap
- [ ] 3.2 List `\T` on the Neovim Cheat Sheet and in `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`
- [ ] 3.3 Use `\T` to put a started task back in book lesson 08
