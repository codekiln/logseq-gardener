## 1. Server

- [x] 1.1 Add `PageMedia::with_embeds` in `media.rs` and `GardenIndex::timestamp_links` in `index/video_links.rs`, with tests in `index/tests.rs`
- [x] 1.2 Answer `textDocument/documentLink` from `GardenIndex::timestamp_links`, with an end-to-end test in `tests/lsp_links.rs`

## 2. Docs and checks

- [x] 2.1 Mention embeds in `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text
- [x] 2.2 Check `gx` in headless Neovim with codekiln's configuration, and measure the request on the encode garden
