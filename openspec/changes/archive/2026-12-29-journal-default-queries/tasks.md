## 1. Index

- [x] 1.1 Keep the journal default queries' text in `GardenSettings`, with `None` for a garden without `logseq/config.edn`
- [x] 1.2 Recognise the template's NOW and NEXT maps in `now_next.rs`, and run each query in a new `journal_queries.rs`, with unit tests for each garden-index scenario
- [x] 1.3 Let the query evaluator run a query that belongs to no block

## 2. Server

- [x] 2.1 Answer `lsg.nowAndNext` with every query's items, and a text-only item for a query that can't run
- [x] 2.2 Update `tests/lsp_now_and_next.rs` for titles, a custom query and an unsupported query

## 3. Neovim plugin

- [x] 3.1 Show text-only items, and change the quickfix title, the empty message and the which-key description
- [x] 3.2 Update `mise run lsp:nvim-check` for the new title and text
- [x] 3.3 List a garden's default queries in LazyVim on a copy of a garden codekiln keeps

## 4. Documentation

- [x] 4.1 Update the default-queries rows on the Tasks and Journals audit pages, and remove the gap
- [x] 4.2 Update the `\jn` keymap page, the Neovim Cheat Sheet, the How-To for editing in Neovim, `doc/lsg.txt` and book lesson 08
- [x] 4.3 Add today's journal entry
