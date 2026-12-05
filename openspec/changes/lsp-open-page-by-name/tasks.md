## 1. Server

- [ ] 1.1 Add a public way to ask the index for page names from typed text in `index/completion.rs`, and the namespace of a page's title, with unit tests
- [ ] 1.2 Add `lsg.openPage` and `lsg.pageNames` to `features/commands.rs` and list them in `executeCommandProvider`
- [ ] 1.3 Add end-to-end tests in `tests/lsp_pages.rs`: a page with a file, an alias, a new page, a namespace child of a page without a file, an empty name, a client without `window/showDocument`, and the names and namespace answers

## 2. URL-safe names (after `lsp-url-safe-page-names` reaches `main`)

- [ ] 2.1 Rebase on `main` and answer `unsafe` and `suggestion` for a new page with a name that is not URL-safe, honouring `keepName`, with end-to-end tests with the setting on and off

## 3. Neovim and docs

- [ ] 3.1 Add `:LsgPage`, its completion, the empty bullet, the unsafe-name prompt and the two suggested keys to `lsg/How To/Edit a Garden in Neovim`
- [ ] 3.2 Run `:LsgPage` in `mise run lsp:nvim-check`, with the fixture garden in a folder of a git repository
- [ ] 3.3 Mention the commands in `lsg/Ref/Command Line` and the `lsg lsp` help text, and add the day's journal entry
- [ ] 3.4 Run `:LsgPage` in headless Neovim with codekiln's configuration on the encode garden, and measure `lsg.pageNames` there
