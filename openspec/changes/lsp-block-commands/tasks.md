## 1. Server

- [x] 1.1 Read a block command context in `completion_context`, with tests in `index/completion.rs`
- [x] 1.2 List the block commands and the blocks they write in `index/block_commands.rs`, with tests
- [x] 1.3 Answer block command items as snippets when the client takes snippets, with an end-to-end test in `tests/lsp_completion.rs`

## 2. Docs and checks

- [ ] 2.1 Mention block commands in `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text
- [ ] 2.2 Check `<que` in headless Neovim with codekiln's configuration, and measure the request on the encode garden
