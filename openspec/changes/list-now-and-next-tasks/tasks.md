## 1. Server

- [x] 1.1 List the NOW and NEXT blocks in `crates/logseq-gardener-sdk/src/index/now_next.rs`, with unit tests for each garden-index scenario
- [x] 1.2 Serve `lsg.nowAndNext` in `crates/logseq-gardener-lsp/src/features/commands.rs`
- [x] 1.3 Add `tests/lsp_now_and_next.rs`, and list the command where the tests expect the advertised commands

## 2. Neovim plugin

- [x] 2.1 Add `:Lsg now` and the default key `\jn`
- [x] 2.2 Check `:Lsg now` in `mise run lsp:nvim-check`, and add `now` to the subcommands `tests/nvim/defaults.lua` expects
- [x] 2.3 List NOW and NEXT tasks in LazyVim on a copy of a garden codekiln keeps

## 3. Documentation

- [x] 3.1 Mark the NOW and NEXT row on `lsg/Ref/Logseq-Desktop-in-Neovim/Tasks` and remove its gap
- [x] 3.2 List `\jn` on the Neovim Cheat Sheet, in `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, in `doc/lsg.txt` and on a keymap page
- [x] 3.3 Use `\jn` in book lesson 08
- [x] 3.4 Add today's journal entry
