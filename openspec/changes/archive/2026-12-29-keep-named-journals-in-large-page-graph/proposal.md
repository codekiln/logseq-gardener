## Why

When a page's neighbourhood is too large for its own file, the published Page graph card draws the page from the global graph file. With Show Journals off it read `_graph/default.bin`, which holds no journal pages, so the card left out the journals the page names and, on a journal page, said "This page has no page graph." Logseq 0.10.15 keeps the journals a page names whatever the switch says: `get-page-referenced-pages` has no journal filter, and only `get-pages-that-mentioned-page` leaves journals out ([`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1201-L1225)). Below the size limit the card already follows Logseq, since [PR #1848 · hide journals in a journal's Page graph until asked](https://github.com/codekiln/logseq-gardener/pull/1848), so large pages were the one place the card still disagreed.

## What Changes

- For a page whose neighbourhood is over the size limit, in a garden with journals, the publisher writes a small file that lists the journals the page names or tags.
- With that file, the card draws the page from `_graph/journals.bin` and, with Show Journals off, leaves out only the journals that name the page and nothing else brings in.
- A journal page over the limit gets its own page graph instead of "This page has no page graph."

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `published-page-graph`: the large-page fallback keeps the journals a page names and draws a journal page's own graph.

## Impact

- `neighbourhood_file` in `crates/logseq-gardener-sdk/src/site/graph.rs`, which chooses each page's file.
- The Page graph card in `crates/logseq-gardener-sdk/src/site/graph.js`, and its tests in `tests/graph.test.cjs`.
- Published sites: each page over the limit gains a file of a few bytes under `_graph/p/`, and the card reads `journals.bin` instead of `default.bin` for it.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
