## 1. Server

- [x] 1.1 Find the first unlinked mention in each block of other documents in `GardenIndex::unlinked_references`, with SDK tests
- [x] 1.2 Answer `lsg.unlinkedReferences` with locations, with end-to-end tests in `tests/lsp_unlinked_references.rs`

## 2. Docs and checks

- [x] 2.1 Add `:LsgUnlinked` to the Neovim guide, and describe the command in `lsg/Ref/Command Line` and the `lsg lsp` help text
- [x] 2.2 Run `:LsgUnlinked` in `mise run lsp:nvim-check`
