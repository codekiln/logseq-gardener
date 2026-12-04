## 1. Server

- [x] 1.1 List names under the namespace that only links write, and their namespace parents, in `GardenIndex::namespace_tree`
- [x] 1.2 End-to-end tests in `tests/lsp_namespace.rs` for a link, a tag, a property value and a link with a trailing slash

## 2. Docs and checks

- [x] 2.1 Say that the tree includes those pages in `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Command Line` and the `lsg lsp` help text
- [x] 2.2 Check hover in headless Neovim with codekiln's configuration, and measure hover on the encode garden
