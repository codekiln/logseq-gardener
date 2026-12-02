## 1. SDK

- [ ] 1.1 Add `index/outline.rs` with `GardenIndex::block_tree`, returning blocks with range, children end, first line, heading level and collapsed flag, and the page properties range
- [ ] 1.2 Add `GardenIndex::search_pages` that ranks titles and aliases of documents with a file, one match per page, title order for an empty query
- [ ] 1.3 Unit tests for a nested outline, a code block holding `- `, a heading, a collapsed block, page properties, an alias match and a journal match

## 2. Server

- [ ] 2.1 Add `features/folding.rs` answering `textDocument/foldingRange`, with `collapsedText` and the kind `region` for collapsed blocks
- [ ] 2.2 Add `features/symbols.rs` answering `textDocument/documentSymbol` and `workspace/symbol`
- [ ] 2.3 Register the requests in `dispatch.rs` and advertise the providers in `capabilities.rs`

## 3. End-to-end tests

- [ ] 3.1 Add `tests/lsp_outline.rs` covering folding ranges of `pages/Recipes.md`, a one-line block, a collapsed block, an unsaved edit, document symbols with a heading, and a workspace symbol query that matches an alias
- [ ] 3.2 Update the capabilities test for the three providers

## 4. Neovim and documentation

- [ ] 4.1 Add fold settings and the `foldclose("region")` autocommand to `lsg/How To/Edit a Garden in Neovim`, and list document and workspace symbols there
- [ ] 4.2 Extend `mise run lsp:nvim-check` to close the fold of `- Apple cake` and check which lines it hides
- [ ] 4.3 Update `lsg lsp help` and the command-line reference if they list features
- [ ] 4.4 Record the `workspace/symbol` response time on the encode garden in the PR
