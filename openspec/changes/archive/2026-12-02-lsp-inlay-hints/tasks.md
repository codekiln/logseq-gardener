## 1. SDK

- [x] 1.1 Add `index/hints.rs` with `GardenIndex::block_hints`, returning the offset, id and shortened first line for each block reference and block embed that ends in a range
- [x] 1.2 Share the lines of a block between `block_summary` and `block_hints` in `index/hover.rs`
- [x] 1.3 Unit tests for a reference, an embed, a range, a missing block, a block without text, a heading, a long line and an id named twice

## 2. Server

- [x] 2.1 Add `features/inlay_hints.rs` answering `textDocument/inlayHint`
- [x] 2.2 Register the request in `dispatch.rs` and advertise `inlayHintProvider` in `capabilities.rs`

## 3. End-to-end tests

- [x] 3.1 Add `tests/lsp_inlay_hints.rs` covering the capability, a reference, an embed, a missing block, a requested range, UTF-16 positions and unsaved edits of the referencing page and of the referenced page

## 4. Neovim and documentation

- [x] 4.1 Add the inlay hint step to `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to turn inlay hints on with the documented setting and check the hint after the embed in `pages/Recipes.md`
- [x] 4.3 Add `textDocument/inlayHint` to `lsg/Ref/Command Line` and to `lsg lsp help`
- [x] 4.4 Record the `textDocument/inlayHint` response time on the encode garden in the PR
