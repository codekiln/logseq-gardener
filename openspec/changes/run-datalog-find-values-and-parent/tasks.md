## 1. Engine

- [ ] 1.1 Read `:find` variables and the aggregates `count`, `count-distinct`, `sum`, `avg`, `min` and `max`, and answer with entities or flattened values
- [ ] 1.2 Add `:block/parent`, a page for a top-level block, to the subset and to a pulled block
- [ ] 1.3 Resolve `:current-block` and `:parent-block` from the query's own block
- [ ] 1.4 Unit tests for the guide's examples 5, 6, 18 and 19, grouping, an empty count, `max`, and the unsupported shapes

## 2. Editor and publisher

- [ ] 2.1 Show a result whose first item is no block or page as values in `run_datalog`, and give values to the publisher's transform and view
- [ ] 2.2 Add `QueryMatches::Values` to the index and show it in the query view, `\jn` and the query results command
- [ ] 2.3 Show values from `gr` in an info message
- [ ] 2.4 Move the "can't run" examples in tests from `:block/parent` to `:block/created-at`, and add the index and server scenarios

## 3. Docs and try

- [ ] 3.1 Update the Queries audit rows and gap table, the compatibility page and the `\jn` key page
- [ ] 3.2 Add today's journal entry
- [ ] 3.3 Try `gr`, `\jn` and the query view with `mise run nvim:try` on logseq-encode-garden
