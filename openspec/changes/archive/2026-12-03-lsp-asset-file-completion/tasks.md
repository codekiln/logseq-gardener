## 1. SDK

- [x] 1.1 Add `CompletionKind::AssetFile` and read an asset destination after `](` in `completion_context`
- [x] 1.2 Add `GardenIndex::asset_files`, `asset_destination` and the asset file candidates in `index/asset_files.rs`
- [x] 1.3 Unit test the listing, a symlinked folder, the ranking, the percent escapes and the limit

## 2. Server

- [x] 2.1 Turn an asset file candidate into a completion item with the kind `File` and the detail `asset file`
- [x] 2.2 Add `/` to the trigger characters

## 3. End-to-end tests

- [x] 3.1 Cover the items, a closing `)`, a page property, a file written after the start and other destinations in `tests/lsp_completion.rs`
- [x] 3.2 Expect `/` among the trigger characters

## 4. Neovim and documentation

- [x] 4.1 Show the completion on `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to complete a link to a file in `assets/`
- [x] 4.3 Describe the completion in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.4 Record the measurements on the encode garden in `design.md` and in the PR
