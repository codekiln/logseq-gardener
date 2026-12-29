## Why

A reader who opens the Page graph card on a journal page in a published garden sees the other journals that name that day, even with Show Journals off. Logseq 0.10.15 leaves every journal out of the pages that mention a page while the switch is off, whatever kind of page is open ([`get-pages-that-mentioned-page`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1201-L1225)). `lsg` treated a journal page as an exception and kept those journals, so the published card shows more than Logseq does. The Neovim page graph list already follows Logseq's rule, so the two views of the same page disagree. Following Logseq keeps one rule for every page and makes the card and the Neovim list show the same pages.

## What Changes

- A journal page's page graph leaves out the journals that name it while Show Journals is off, and adds them, flagged as journal-only, when it is on.
- Journals that the journal page itself names stay in the graph either way, as in Logseq.
- The published Page graph card and its per-page files follow, since they draw the SDK's page graph.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-graph`: a page's neighbourhood leaves out referring journals while journals are off on a journal page too.

## Impact

- `GraphIndex::neighbourhood_at` in `crates/logseq-gardener-sdk/src/graph.rs` and its tests.
- Published sites: each journal page's `_graph/p/<hash>.json` file loses the journal-only nodes when the site is built without journals.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
