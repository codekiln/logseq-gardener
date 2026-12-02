## 1. SDK

- [x] 1.1 Add `GardenIndex::new_pages` in `index/new_pages.rs`, listing the pages without a file that a range of a document names
- [x] 1.2 Unit test a link, a tag, an embed, a property value, a date, a repeated page, a cursor, a file with another title and an empty buffer

## 2. Server

- [x] 2.1 Add `features/code_actions.rs`, advertise `codeActionProvider` and answer `textDocument/codeAction`
- [x] 2.2 Answer with no action for an editor that creates no files, for an `only` list without `refactor` and for a path that holds a file with text

## 3. End-to-end tests

- [x] 3.1 Add `tests/lsp_code_actions.rs` covering the capability, the edit, a whole page, a date in an unsaved buffer with UTF-16 positions, the `only` list, an editor that creates no files and a file the server has not read
- [x] 3.2 Let the test client leave `create` out of its capabilities and keep an existing file on a `create` with `ignoreIfExists`

## 4. Neovim and documentation

- [x] 4.1 Add the step "Create the file of a linked page" to `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to apply the code action on `[[Fruit/Quince]]`
- [x] 4.3 Describe the code action in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.4 Record the request's response time on the encode garden in `design.md` and in the PR
