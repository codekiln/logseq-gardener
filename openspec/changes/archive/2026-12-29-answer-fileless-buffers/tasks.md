## 1. SDK

- [x] 1.1 Split `GardenIndex::insert` so `GardenIndex::detached` parses a text as a document without adding it
- [x] 1.2 Add `summary_in`, `definition_in`, `planning_date_definition_in`, `namespace_in`, `named_subject_in`, `highlights_in` and `query_matches_in`, and make the path forms call them

## 2. Language server

- [x] 2.1 Keep a detached document for each open buffer the index holds no document for, and add `open_document` in `server.rs`: the indexed document of the URI, or that detached document
- [x] 2.2 Answer hover, definition, references and document highlights from `open_document`; references in plain text of a detached document answer null
- [x] 2.3 Test hover, definition, references, highlights and plain text in a `lsg://journals` buffer in `tests/lsp_navigation.rs`

## 3. Neovim

- [x] 3.1 Remove the Journals view's own `gd` and the deferred remap that kept it over LazyVim's
- [x] 3.2 Try `K`, `gd` and `<CR>` in the view with `mise run nvim:try` on a real garden

## 4. Docs

- [x] 4.1 Update the `\ja` keymap page and the How-To's Journals view step
- [x] 4.2 Update the Journals view row and remove the gap in the Logseq-Desktop-in-Neovim Journals page
- [x] 4.3 Add today's docs journal entry
