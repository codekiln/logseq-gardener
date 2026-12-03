## 1. SDK

- [x] 1.1 Add `AssetLink` and `asset_file` in `index/occurrences.rs`, and record each document's asset links in `IndexedDocument::asset_links`
- [x] 1.2 Add `ProblemKind::MissingAsset` and report it from `GardenIndex::problems` for each asset link whose file does not exist
- [x] 1.3 Unit test the destinations Logseq reads as an asset, links in blocks, properties and quotes, links in code, and a file that appears

## 2. Server

- [x] 2.1 Register the watcher pattern `assets/**` and follow `assets/` in the server's own watcher
- [x] 2.2 Compute the diagnostics again for an event beneath `assets/` without reading a document

## 3. End-to-end tests

- [x] 3.1 Cover the warning, a file that appears, a file that changes, a file that is deleted and an edit that removes the link in `tests/lsp_diagnostics.rs`
- [x] 3.2 Cover a client that watches no files
- [x] 3.3 Expect `assets/**` among the registered watchers in `tests/lsp.rs`

## 4. Neovim and documentation

- [x] 4.1 List the warning on `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to show the warning and clear it when the file appears
- [x] 4.3 Describe the warning and the watched folder in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.4 Record the measurements on the encode garden in `design.md` and in the PR
