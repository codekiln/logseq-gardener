## 1. Completion

- [x] 1.1 Add `typed_row_place` to `page_search.rs`, with a unit test for each place
- [x] 1.2 Offer the page the typed text names in that place in `page_candidates`, leaving out the page being edited and the journal for the typed date, with a test for `)` and for text that names no page

## 2. Parity harness

- [x] 2.1 Compare trimmed names in `scripts/parity/lsp_pages.py`, and list pages past the first ten and pages outside the checkout as expected differences
- [x] 2.2 Click "Choose a folder" without waiting for navigation in `scripts/parity/logseq-menu/menu.mjs`
- [x] 2.3 Check sampled names in the Logseq app with `mise run parity:menu`, and run `mise run parity:pages --check` on logseq-encode-garden before and after

## 3. Follow-up

- [x] 3.1 Open a `parity` issue for the pages from tracked Markdown files outside `pages/` and `journals/` that `lsg lsp` leaves out
- [x] 3.2 Check typing speed with `mise run lsp:typing` before and after
