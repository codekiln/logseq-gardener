## Why

Typing a page's whole name after `[[` should offer that page, as Logseq 0.10.15's menu does. In logseq-encode-garden, `lsg lsp` left out 161 pages that Logseq offers, such as `19/9/4` and `)`. Logseq's search drops slashes, underscores, spaces and parentheses from the typed text, so `19/9/4` becomes `1994` and `)` becomes nothing, and the search misses those pages in lsg and in Logseq alike. Logseq still shows them, because its menu always lists the typed text as a row, and that row is the page when a page has that name. lsg left the row out, since an editor keeps the typed text anyway. The Logseq desktop app, checked on 2026-12-29, showed each sampled page first. The comparison harness also counted pages that Logseq ranks past the first ten, and pages lsg leaves out on purpose, as misses. The design's Context has the evidence.

## What Changes

- `[[` and `#` completion lists the page that the typed text names where Logseq's menu lists the typed text: first, or second when the first name starts with the typed text. Text that names no page still adds no row.
- `mise run parity:pages` compares names without the spaces at their ends, as Logseq's menu trims them, and lists two more expected differences apart from the misses: pages offered past the first ten in Logseq's own order, and pages from Markdown files outside `pages/` and `journals/` that a fresh checkout of the garden would not hold.
- `mise run parity:menu` no longer times out on a large garden while Logseq parses it.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `garden-index`: Page name candidates list the page the typed text names where Logseq's menu lists the typed text.
- `parity-comparison-harness`: The completion page check trims names and counts two more expected differences apart.

## Impact

- `crates/logseq-gardener-sdk/src/page_search.rs` and `src/index/completion.rs`.
- `scripts/parity/lsp_pages.py` and `scripts/parity/logseq-menu/menu.mjs`.
- No change to typing speed: `mise run lsp:typing` gives a 95th percentile of 1.9 ms before and after.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
