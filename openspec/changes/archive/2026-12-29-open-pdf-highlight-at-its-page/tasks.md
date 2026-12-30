## 1. Server

- [x] 1.1 Find PDF highlight blocks and their PDFs in the SDK index, with tests for each scenario
- [x] 1.2 Answer document links for highlight blocks and for references and embeds of them

## 2. Plugin

- [x] 2.1 Add `lua/lsg/pdf.lua`: the `gx` that opens a `.pdf#page=<n>` link in a reader told the page
- [x] 2.2 Add the `open_link` key and the `pdf_reader` option, with help text
- [x] 2.3 Test the reader choice and the fallback in the Neovim tests

## 3. Docs

- [x] 3.1 Update the Assets audit page: the row, its Learn it link, and the gap's row
- [x] 3.2 Add the key to the How To on editing a graph in Neovim and the Neovim Cheat Sheet, and to a book lesson that covers assets
- [x] 3.3 Add the docs journal entry

## 4. Check

- [x] 4.1 Try it with `mise run nvim:try` on a garden with an `hls__` page
