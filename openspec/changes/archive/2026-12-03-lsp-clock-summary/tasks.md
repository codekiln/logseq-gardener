## 1. Index

- [x] 1.1 Add `GardenIndex::clock_summaries` to `logbook.rs`, with unit tests for the total, the markers, open lines and the text of the total

## 2. Server

- [x] 2.1 Add the summaries to the answer of `textDocument/inlayHint`, with a tooltip of the `CLOCK:` lines
- [x] 2.2 Add end-to-end tests to `tests/lsp_inlay_hints.rs`

## 3. Docs and checks

- [x] 3.1 Describe the hint in `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Command Line` and the `lsg lsp` help text
- [x] 3.2 Check the hint in headless Neovim with codekiln's configuration, and measure the request on a garden the size of the encode garden
