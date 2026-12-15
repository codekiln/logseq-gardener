## Why

Logseq shows a Hierarchy section at the bottom of each page that has pages under its namespace, and it lists pages that only links name, which exist in the graph without a file ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)). In Neovim, `lsg lsp` draws that tree only on a `{{namespace …}}` macro's hover, so a person cannot see the pages under `My/AI` without searching ([Issue #1034](https://github.com/codekiln/logseq-gardener/issues/1034)).

## What Changes

- Hover on a page link, tag or property value that names a page adds a `Hierarchy` list after the page's summary: the pages under the page, as the `{{namespace …}}` hover lists them, including pages that only links name. It lists the first 20 and says how many more there are.
- A journal and a page with nothing under it show no list.
- Docs: the Neovim guide and `lsg/Ref/Command Line`.

Issue #1034 also asks for a way to see the hierarchy of the page being edited, which a link's hover does not reach. That part stays open.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: hover on a page lists the pages under it.

## Impact

- `crates/logseq-gardener-sdk/src/index/hover.rs`: `PageSummary` gains `hierarchy`, read from `GardenIndex::namespace_tree`. Its tests, docs pages and the docs journal.

## Citations

- [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)
- [lsg/Ref/Logseq Compatibility/Hierarchy](https://codekiln.github.io/logseq-gardener/lsg/Ref/Logseq%20Compatibility/Hierarchy/)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
