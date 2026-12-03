## Why

In Logseq a `{{query …}}` shows the blocks or pages it matches below it. In Neovim the query is plain text, and nothing lists what it matches, although 28 pages and journals of codekiln's garden hold a query. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #754 — List the blocks a simple query matches from lsg lsp](https://github.com/codekiln/logseq-gardener/issues/754) scopes this change.

## What Changes

- Find references (`gr` in LazyVim) on a `{{query …}}` lists the first line of each block the query matches, or the start of each page's file for a query that returns pages, in the order the publisher shows them.
- The server answers a query that does not parse with an error and a warning that holds the parse error.
- The server keeps the references of every page between queries and reads again only the documents that changed.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the index finds the `{{query …}}` at an offset and evaluates it over the garden with the shared query evaluator.
- `language-server`: find references on a query lists what the query matches.

## Impact

- `crates/logseq-gardener-sdk/src/index/queries.rs` is new. It builds a `ReferenceIndex` keyed by `PageId` and evaluates the query with `QueryGraph`, the evaluator the publisher uses.
- `features/references.rs` in `crates/logseq-gardener-lsp` asks the index for query matches before page references. `features/sync.rs`, `features/watch.rs` and `server.rs` mark the documents that changed.
- `tests/lsp_queries.rs` is new.
- No new dependencies.
- codekiln's Neovim needs no change: LazyVim maps `gr` to find references.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
