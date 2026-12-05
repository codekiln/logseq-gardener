## 1. Server

- [x] 1.1 Read a `/` command context in `completion_context`, with tests in `index/completion.rs`
- [x] 1.2 List the `/` commands and the text they write in `index/slash_commands.rs`, sharing the ranking of `index/block_commands.rs`, with tests
- [x] 1.3 Pass the local time to `completions_in` and answer `/` command items, with an end-to-end test in `tests/lsp_completion.rs`

## 2. Docs and checks

- [x] 2.1 Mention `/` commands in `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text
- [x] 2.2 Check `/tod` and `/under` in headless Neovim with codekiln's configuration, and measure the request on the encode garden
