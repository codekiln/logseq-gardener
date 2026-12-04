## 1. Index

- [x] 1.1 Record `#+BEGIN_NAME` and `#+END_NAME` of each block while reading a document and add `BlockDelimiter` tokens in `syntax_tokens`, with a unit test

## 2. Server

- [x] 2.1 Send `BlockDelimiter` tokens as `keyword`, with an end-to-end test in `tests/lsp_semantic_tokens.rs`

## 3. Docs and checks

- [x] 3.1 Describe the colour in `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Command Line` and the `lsg lsp` help text
- [x] 3.2 Check the colour in headless Neovim with codekiln's configuration, and measure the request on the encode garden
