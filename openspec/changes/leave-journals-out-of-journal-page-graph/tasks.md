## 1. Page graph

- [x] 1.1 Leave out every referring journal in `GraphIndex::neighbourhood_at` while journals are off, and flag it `JOURNAL_ONLY` when on
- [x] 1.2 Replace the test that kept a journal page's graph the same either way with one that covers journals naming a journal, journals a journal names, a page naming a journal, and the match with `page_links`

## 2. Check

- [x] 2.1 Publish logseq-encode-garden inside the worktree and check a journal page's `_graph/p/<hash>.json` with and without journals
- [x] 2.2 Add the changelog entry and the docs journal entry
