## Why

In Logseq a `#+BEGIN_QUERY` block shows what its map's `:query` matches below it. In Neovim, `gr` on the block lists the links to the current page, because the cursor is in plain text to `lsg lsp`. [PR #755 — list the blocks a query matches](https://github.com/codekiln/logseq-gardener/pull/755) made `gr` list the matches of a `{{query …}}`. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #763 — list the matches of a #+BEGIN_QUERY block with gr](https://github.com/codekiln/logseq-gardener/issues/763) scopes this change. The one `#+BEGIN_QUERY` block in codekiln's garden, on `GitP/A`, is a Datalog query over pages that lists the podcast's episodes.

## What Changes

- Find references (`gr` in LazyVim) anywhere from `#+BEGIN_QUERY` to `#+END_QUERY` lists what the map's `:query` matches.
- A `:query` in the simple query language lists blocks or pages as a `{{query …}}` does. `:remove-block-children? false` keeps a block whose parent block also matches.
- A Datalog `:query` over pages lists the start of each page's file that the query and its `:result-transform` leave. A `:view` is left out, since the list takes its place.
- A map that does not read, or a Datalog form outside the subset the publisher runs, answers with an error and a warning that names the problem.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the index finds the `#+BEGIN_QUERY` block at an offset and evaluates its map with the shared simple query evaluator or the shared Datalog subset.
- `language-server`: find references on a query block lists what the query matches.

## Impact

- `crates/logseq-gardener-sdk/src/index/queries.rs` finds the query block, reads its map with `parse_advanced` and runs a Datalog `:query` with `run_advanced`, the functions the publisher uses.
- `features/references.rs` in `crates/logseq-gardener-lsp` needs no new code; its doc comment names the query block.
- `tests/lsp_queries.rs` gains tests of query blocks.
- No new dependencies.
- codekiln's Neovim needs no change: LazyVim maps `gr` to find references.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
