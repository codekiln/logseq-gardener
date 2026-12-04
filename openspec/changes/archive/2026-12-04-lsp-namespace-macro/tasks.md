## 1. Server

- [x] 1.1 Add `GardenIndex::namespace_at` and `NamespaceTree` in the SDK, sharing the macro scanner of `queries.rs`, with unit tests
- [x] 1.2 Answer hover and find references on the macro, with end-to-end tests in `tests/lsp_namespace.rs`

## 2. Docs and checks

- [x] 2.1 Describe both answers in `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Command Line` and the `lsg lsp` help text
- [x] 2.2 Check hover and `gr` in headless Neovim with codekiln's configuration, and measure both requests on the encode garden
