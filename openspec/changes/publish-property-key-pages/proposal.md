## Why

Logseq 0.10.15 makes a page for each property key a block writes and lists that block in the page's Linked References: `extract-properties` ([`block.cljs` L203-L237](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L203-L237)) adds the pages from `get-page-refs-from-property-names` ([L134-L149](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L134-L149)) to the block's references. `lsg publish` counts property keys only in the graph view, so the encode garden's Logseq build has about a hundred pages, such as `created-by` and `see-also`, that `lsg` does not publish ([#1025](https://github.com/codekiln/logseq-gardener/issues/1025)). PR #1057 did the same for `lsg lsp` references.

## What Changes

- The reference index gives each block a reference to the page of every property key it writes, unless the key is built in, is in `:property-pages/excludelist`, or `:property-pages/enabled?` is off. A key takes the form Logseq stores: `Due_Date` makes `due-date`.
- The publisher writes a reference-only page for each such key that has no file, with Linked References listing the blocks that write it.
- Fix: in the default `:lsg/hierarchy-rows :logseq` mode, a reference-only page that a Hierarchy lists was also written as a generated namespace page, so the site manifest listed it twice. It now appears once, as a reference-only page.
- The reference-only page byte budget already rose to 12 KB in #1065.

## Capabilities

### New Capabilities

### Modified Capabilities

- `published-reference-only-pages`: property keys make pages, and a reference-only page is listed once.

## Impact

`references.rs`, `reference_only.rs`, `title_spellings.rs`, `garden_settings.rs`, `publication.rs`, `site/references.rs`, `site/hierarchy.rs`, `site/mod.rs` and their tests. On the encode garden, 115 more reference-only pages; the site grows from 798 MB to 805 MB and the build from 13 s to 14 s. Linked References files of reference-only pages total 8.61 MB (budget 10 MB) and Unlinked References 7.95 MB (budget 15 MB).
