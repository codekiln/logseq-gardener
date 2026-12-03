## 1. SDK

- [x] 1.1 Find the `#+BEGIN_QUERY` block at an offset in `index/queries.rs`
- [x] 1.2 Evaluate a simple `:query` with `:remove-block-children?`
- [x] 1.3 Run a Datalog `:query` over page records with its `:result-transform` and without its `:view`

## 2. End-to-end tests

- [x] 2.1 Add query-block tests to `tests/lsp_queries.rs`: a simple map, kept children, a Datalog query over pages, a Datalog form outside the subset and a map that does not read

## 3. Neovim and documentation

- [x] 3.1 Describe references on a query block in `lsg/How To/Edit a Garden in Neovim`
- [x] 3.2 Describe the answer in `lsg/Ref/Command Line` and in `lsg lsp help`
- [x] 3.3 Record what Neovim showed and the request times in `design.md` and in the PR
