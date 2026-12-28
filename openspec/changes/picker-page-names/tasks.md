## 1. The server command

- [x] 1.1 Add `lsg.pageTitles` to `crates/logseq-gardener-lsp/src/features/commands.rs`, answering with each indexed document's title by URI
- [x] 1.2 Test it in `tests/lsp_page_titles.rs`: a namespaced page, a `title::` with an alias, a page in another letter case, a journal in a custom title format, a journal whose name is no date, and an unsaved title; add it to the advertised commands in `tests/lsp_block_ids.rs`

## 2. Neovim

- [x] 2.1 Add `lua/lsg/picker.lua`: keep the titles per garden, wrap snacks.nvim's `format.filename` and `preview.file`, and give `'quickfixtextfunc'` a function when the user has none
- [x] 2.2 Add the option `picker_names`, the key action `toggle_picker_names` on `<leader>uR` and the `Snacks.toggle` `lsg_picker_names`; let `winbar.fit` take the separator
- [x] 2.3 Add `tests/nvim/quickfix_names.lua` to `mise run lsp:nvim-check` and `tests/nvim/picker_names.lua` to `mise run nvim:lazyvim-check`
- [x] 2.4 Try `gr`, `<leader>sd` and `\u` on a copy of a garden codekiln keeps with `mise run nvim:try`, and a non-garden Markdown project, and record what each showed in the pull request

## 3. Document it

- [x] 3.1 Document `picker_names` and `<leader>uR` in `doc/lsg.txt`
- [x] 3.2 Update the Linked references and Unlinked references rows of `lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages`, list `<leader>uR` on the Neovim Cheat Sheet with its keymap page, mention the names in lesson 3 of the book, and record the filter gap with [Issue #1625](https://github.com/codekiln/logseq-gardener/issues/1625)
- [x] 3.3 Add today's entry to the docs journal
