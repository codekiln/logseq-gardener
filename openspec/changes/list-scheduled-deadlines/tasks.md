## 1. Server

- [x] 1.1 Read `:scheduled/future-days` in `crates/logseq-gardener-sdk/src/garden_settings.rs`
- [x] 1.2 List the scheduled and deadline blocks in `crates/logseq-gardener-sdk/src/index/planning_dates.rs`, with unit tests for each garden-index scenario
- [x] 1.3 Serve `lsg.scheduledDeadlines` in `crates/logseq-gardener-lsp/src/features/commands.rs`
- [x] 1.4 Add `tests/lsp_scheduled_deadlines.rs`, and list the command where the tests expect the advertised commands

## 2. Neovim plugin

- [x] 2.1 Add `:Lsg scheduled` and the default key `\js`
- [x] 2.2 Check `:Lsg scheduled` in `mise run lsp:nvim-check`, and add `scheduled` to the subcommands `tests/nvim/defaults.lua` expects
- [x] 2.3 List the coming week's tasks in LazyVim on a copy of a garden codekiln keeps

## 3. Documentation

- [x] 3.1 Mark the list row on `lsg/Ref/Logseq-Desktop-in-Neovim/Tasks` and remove its gap
- [x] 3.2 List `\js` on the Neovim Cheat Sheet, in `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, in `doc/lsg.txt` and on a keymap page
- [x] 3.3 Use `\js` in book lesson 08
- [x] 3.4 Add today's journal entry
