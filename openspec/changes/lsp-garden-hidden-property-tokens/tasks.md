## 1. Index

- [x] 1.1 Add `syntax_tokens_hiding`, which also marks the lines of the given keys as `HiddenProperty`, with a unit test

## 2. Server

- [x] 2.1 Pass the garden's `hidden_properties` from the semantic tokens request, with an end-to-end test in `tests/lsp_semantic_tokens.rs`

## 3. Docs and checks

- [x] 3.1 Name `:block-hidden-properties` in `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Command Line` and the `lsg lsp` help text
- [x] 3.2 Check the colour in headless Neovim with codekiln's configuration, and measure the request on the encode garden
