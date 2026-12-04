## 1. Server

- [x] 1.1 Add `IndexedDocument::timestamp_links` in the SDK, reusing `PageMedia`, with tests in `index/tests.rs`
- [x] 1.2 Advertise a document link provider and answer `textDocument/documentLink`, with end-to-end tests in `tests/lsp_links.rs`

## 2. Docs and checks

- [x] 2.1 Describe the links in `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Command Line` and the `lsg lsp` help text
- [x] 2.2 Check `gx` in headless Neovim with codekiln's configuration, and measure the request on the encode garden
