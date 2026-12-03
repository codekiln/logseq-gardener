## 1. SDK

- [x] 1.1 Add `GardenIndex::block_page` in `index/block_pages.rs`, planning the new page's file and the edits to the block's document
- [x] 1.2 Unit test a block with properties and a `collapsed::` line, a heading with a task marker and a priority, a first line that is one link, a date, the blocks that get no plan, and nested blocks indented with spaces

## 2. Server

- [x] 2.1 Answer `textDocument/codeAction` with the action `Turn into the page <name>` of the kind `refactor.extract`, and advertise the kind
- [x] 2.2 Take a kind for an `only` entry that names it or a kind above it

## 3. End-to-end tests

- [x] 3.1 Extend `tests/lsp_code_actions.rs` with the edit and its result on disk, a collapsed block typed in an unsaved buffer with UTF-16 positions, the `only` list, a selection that reaches into the nested blocks, an editor that creates no files and a file the server has not read

## 4. Neovim and documentation

- [x] 4.1 Add the step "Turn a block into a page" to `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to apply the code action on `- Pear tart`
- [x] 4.3 Describe the action in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.4 Record the request's response time on the encode garden in `design.md` and in the PR
