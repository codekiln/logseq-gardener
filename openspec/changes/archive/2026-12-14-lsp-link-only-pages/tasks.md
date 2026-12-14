## 1. SDK

- [x] 1.1 Add `GardenIndex::written_page_names` and `GardenIndex::link_only_pages` in `index/written_names.rs`, with each document's first spellings and a cache
- [x] 1.2 Offer link-only pages from `page_names`, leaving out the name being typed
- [x] 1.3 Read link-only namespace children in `namespace_tree` from the same set
- [x] 1.4 Test agreement with `reference_only::find` on the fixture garden, and add the ignored test for any garden

## 2. Language server

- [x] 2.1 Give `CandidateKind::Linked` the item kind File and the detail `linked, no file yet`
- [x] 2.2 Add end-to-end tests in `tests/lsp_completion.rs`

## 3. Check

- [x] 3.1 Run the journal replay on the encode garden: no link-only misses
- [x] 3.2 Measure completion on the encode garden against the 100 ms target
- [x] 3.3 Update the docs and the docs journal
