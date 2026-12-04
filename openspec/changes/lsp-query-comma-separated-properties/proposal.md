## Why

A garden can list property keys in `:property/separated-by-commas`, and Logseq 0.10.15 then reads `authors:: Ann Lee, Bo Chen` as references to the pages `Ann Lee` and `Bo Chen`. Logseq's `{{query [[Ann Lee]]}}` matches that block. In Neovim, `gr` on the same query lists what `lsg lsp` matches, and that list leaves the block out, though `gr` on `Ann Lee` itself already finds it. [Issue #884 — Count names under :property/separated-by-commas keys in lsg lsp's query matches](https://github.com/codekiln/logseq-gardener/issues/884) scopes this change.

## What Changes

- `Contribution::from_document_with_keys` collects a document's references and reads the value of each of the garden's comma-separated keys as a list of page names, as it reads `tags::`. `Contribution::from_document` keeps its behaviour.
- The garden index builds its query references with the garden's `comma_separated_properties`, so a `{{query …}}` or a simple `#+BEGIN_QUERY` in `lsg lsp` matches a block that names the page under one of those keys.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: query matches count the page names in the values of the garden's comma-separated keys.

## Impact

- `crates/logseq-gardener-sdk/src/references.rs` gains `Contribution::from_document_with_keys`.
- `crates/logseq-gardener-sdk/src/index/queries.rs` passes the keys.
- Published sites and the other `lsg` commands call `Contribution::from_document` and read these values as before. No new dependencies. codekiln's Neovim needs no change.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`get-page-ref-names-from-properties` in Logseq 0.10.15's `graph_parser/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L165-L185)
- [`separated-by-commas?` and `parse-property-refs` in Logseq 0.10.15's `graph_parser/text.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/text.cljs#L141-L163)
- [The `page-ref` query rule in Logseq 0.10.15's `db/rules.cljc`](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc#L140-L143)
