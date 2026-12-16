## 1. Server

- [x] 1.1 In `open_page`, answer with `unsafe` and `suggestion` for a new name that is not URL-safe in a garden that sets `:lsg/url-safe-page-names true`, and take `{"keepName": true}`
- [x] 1.2 Add end-to-end tests in `tests/lsp_pages.rs` for a new unsafe name, a kept name, an existing page with an unsafe name, a safe new name and a garden without the setting

## 2. Neovim and docs

- [x] 2.1 Ask with `vim.ui.select` in `lua/lsg/commands.lua` and open the choice with `keepName`
- [x] 2.2 Run the prompt in `mise run lsp:nvim-check` through `tests/nvim/url_safe.lua`
- [x] 2.3 Mention `keepName` in the `lsg lsp` help text and `lsg/Ref/Command Line`, and add the day's journal entry
- [ ] 2.4 Describe the prompt in `lsg/How To/Edit a Garden in Neovim`, in the guide rewrite of [PR #1131 · lead the Neovim guide with the plugin's install and keys](https://github.com/codekiln/logseq-gardener/pull/1131)
