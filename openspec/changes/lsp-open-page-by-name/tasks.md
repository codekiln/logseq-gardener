## 1. Server

- [x] 1.1 Add `lsg.openPage` and `lsg.pageNames` to `features/commands.rs` and list them in `executeCommandProvider`
- [x] 1.2 Add end-to-end tests in `tests/lsp_pages.rs`: a page with a file, an alias, a new page, a namespace child of a page without a file, an empty name, a client without `window/showDocument`, and the names and namespace answers

## 2. Neovim and docs

- [x] 2.1 Add `:LsgPage`, its completion, the empty bullet, and the two suggested keys to `lsg/How To/Edit a Garden in Neovim`
- [x] 2.2 Run `:LsgPage` in `mise run lsp:nvim-check`, with the fixture garden in a folder of a git repository
- [x] 2.3 Mention the commands in `lsg/Ref/Command Line` and the `lsg lsp` help text, and add the day's journal entry
- [x] 2.4 Run `:LsgPage` in headless Neovim with codekiln's configuration on the encode garden, and measure `lsg.pageNames` there
