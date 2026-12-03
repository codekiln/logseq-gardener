## 1. SDK

- [x] 1.1 Plan the edit to a page's file in `GardenIndex::block_page` for a name that one other page or journal with a file answers to
- [x] 1.2 Unit test a title, an alias, a journal, a page that ends with an empty bullet, a page of properties only, a page without a line break at its end, the block's own page and a name that two pages answer to

## 2. Server

- [x] 2.1 Answer `textDocument/codeAction` with the action `Add to the page <title>`, whose edit inserts the nested blocks at the end of the page's file

## 3. End-to-end tests

- [x] 3.1 Extend `tests/lsp_code_actions.rs` with the edit and its result on disk, the `only` list, unsaved edits of both documents with UTF-16 positions, and a block that names its own page

## 4. Neovim and documentation

- [x] 4.1 Describe the action in the step "Turn a block into a page" of `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to apply the code action on `- [[Fruit/Pear]]` in `pages/Fruit.md`
- [x] 4.3 Describe the action in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.4 Record the request's response time on the encode garden in `design.md` and in the PR
