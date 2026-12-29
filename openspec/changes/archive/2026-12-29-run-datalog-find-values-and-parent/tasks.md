## 1. Engine

- [x] 1.1 Read `:find` variables and the aggregates `count`, `count-distinct`, `sum`, `avg`, `min` and `max`, and answer with entities or flattened values
- [x] 1.2 Add `:block/parent`, a page for a top-level block, to the subset and to a pulled block
- [x] 1.3 Resolve `:current-block` and `:parent-block` from the query's own block
- [x] 1.4 Unit tests for the guide's examples 5, 6, 18 and 19, grouping, an empty count, `max`, and the unsupported shapes

## 2. Editor and publisher

- [x] 2.1 Show a result whose first item is no block or page as values in `run_datalog`, and give values to the publisher's transform and view
- [x] 2.2 Add `QueryMatches::Values` to the index and show it in the query view, `\jn` and the query results command
- [x] 2.3 Show values from `gr` in an info message
- [x] 2.4 Move the "can't run" examples in tests from `:block/parent` to `:block/created-at`, and add the index and server scenarios

## 3. Docs and try

- [x] 3.1 Update the Queries audit rows and gap table, the compatibility page and the `\jn` key page
- [x] 3.2 Add today's journal entry
- [x] 3.3 Try `gr`, `\jn` and the query view with `mise run nvim:try` on logseq-encode-garden
- [x] 3.4 Show the server's messages from the plugin's client handler, since LazyVim's noice.nvim drops them, and check it in `mise run lsp:nvim-check`
