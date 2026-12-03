## 1. SDK

- [x] 1.1 Find the `{{query …}}` macro at an offset in `index/queries.rs`
- [x] 1.2 Evaluate the query over a `ReferenceIndex` keyed by `PageId` and answer with block and page places
- [x] 1.3 Keep the reference index in a `QueryIndex` and read again only the documents marked as changed

## 2. Server

- [x] 2.1 Answer `textDocument/references` on a query in `features/references.rs`, with an error and a warning for a query that does not parse
- [x] 2.2 Mark changed documents from `features/sync.rs`, `features/watch.rs` and `server.rs`

## 3. End-to-end tests

- [x] 3.1 Add `tests/lsp_queries.rs`: blocks, pages, an empty query, a query that does not parse, a link inside a query, and edits between queries

## 4. Neovim and documentation

- [x] 4.1 Describe references on a query in `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Describe the answer in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 4.3 Record the request times in `design.md` and in the PR
