## 1. Engine

- [x] 1.1 Rewrite `query_datalog.rs` as a join over binding tuples: any number of entity variables, `:in $ ?a …`, page and block attributes, `_`, comparisons and literal sets; infer each variable's kind
- [x] 1.2 Add a graph trait the engine reads entities through, with a pages-only graph for the publisher
- [x] 1.3 Resolve `:inputs` as Logseq does, and keep their values in `parse_advanced`
- [x] 1.4 Unit tests: the template's NOW and NEXT parse, inputs resolve, joins, kind conflicts, step limit, unsupported `or`/`not`/ms inputs

## 2. Garden index

- [x] 2.1 Expose block facts from `QueryGraph` and build the block graph for the engine
- [x] 2.2 Make `datalog_matches` answer with blocks for a query over blocks: own block out, transform, children out, map results back by `:db/id`
- [x] 2.3 Run default queries over blocks in `journal_queries`; remove the hand-built NOW and NEXT
- [x] 2.4 Make the publisher refuse a block query, naming the attribute
- [x] 2.5 Update index and LSP tests to the new scenarios

## 3. Docs and try

- [x] 3.1 Update the Queries audit rows and gap table, the How-To on editing a graph in Neovim, the `\jn` key page and the book's lesson on tasks; the cheat sheet's `\jn` row still holds
- [x] 3.2 Add today's journal entry
- [x] 3.3 Try `gr` and `\jn` with `mise run nvim:try` on logseq-encode-garden
- [x] 3.4 Open a follow-up issue for `or`, `not` and `:rules`
