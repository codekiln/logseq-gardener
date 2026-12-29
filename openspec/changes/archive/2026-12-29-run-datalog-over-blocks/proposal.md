## Why

Most advanced queries people write in Logseq find blocks, not pages: tasks by marker, blocks on recent journals, blocks that link a page. Logseq 0.10.15 lists those blocks under the query. In LazyVim, `lsg` runs a Datalog query only over pages, so `gr` on a block query shows a warning, and `\jn` can show NOW and NEXT only because they are built by hand from Logseq's template. Any other default query over blocks shows a "can't run yet" line ([Issue #1741](https://github.com/codekiln/logseq-gardener/issues/1741)).

The choice was between hand-building more lists and teaching the existing Datalog engine about blocks. Hand-built lists cover only the queries someone thought of; one engine covers every query in the subset, NOW and NEXT included. The open question is how large a subset is enough: this one covers Logseq's template and common task queries, and leaves `or`, `not` and rules for later. The design's Context lists the attributes and inputs.

## What Changes

- The Datalog subset reads `:in $ ?a …` with the map's `:inputs`, any number of entity variables, block attributes (`:block/marker`, `:block/priority`, `:block/content`, `:block/page`, `:block/refs`, `:block/path-refs`, `:block/properties`), the page attributes `:block/journal?` and `:block/journal-day`, the wildcard `_`, and the predicates `<`, `>`, `<=` and `>=`.
- `:inputs` resolve as Logseq resolves them: `:today`, `:yesterday`, `:tomorrow`, relative days such as `:-14d`, `:+1w` and `:14d-before`, `:query-page` and `:current-page`; strings, numbers and booleans pass through; a keyword Logseq leaves unresolved stays a keyword; an input `lsg` can't resolve yet, such as `:right-now-ms`, is an unsupported-form error.
- A query that pulls blocks hands its `:result-transform` the blocks as Logseq's `pull [*]` maps, with `:block/page` as the page's name, title and journal day.
- `gr` in a `#+BEGIN_QUERY` block lists the blocks of a Datalog query over blocks, leaving out the query's own block and, unless `:remove-block-children? false`, a block whose parent is listed.
- `\jn` runs every default query over blocks. NOW and NEXT run through the same engine, and the hand-built lists go.
- The published site keeps running Datalog only over pages, and names the block attribute in its `Query failed:` line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-advanced-queries`: the Datalog subset grows to blocks, inputs and comparisons, and gains a requirement for running it over blocks.
- `garden-queries`: the example of a form outside the subset becomes `or`, since `:block/marker` is now in it.
- `garden-index`: a query block's Datalog query over blocks answers with blocks; default queries over blocks run, and NOW and NEXT run as queries.
- `language-server`: `gr` on a Datalog query over blocks answers with the blocks; `\jn`'s example of a query it can't run uses `or`.

## Impact

- `crates/logseq-gardener-sdk/src/query_datalog.rs`: the engine, rewritten as a join over pages and blocks.
- `crates/logseq-gardener-sdk/src/query.rs`: `parse_advanced` keeps the `:inputs`; `QueryGraph` exposes block facts.
- `crates/logseq-gardener-sdk/src/query_advanced.rs`: the publisher refuses a query over blocks.
- `crates/logseq-gardener-sdk/src/index/queries.rs`, `index/journal_queries.rs`, `index/now_next.rs`: block results in the editor; the hand-built lists removed.
- Docs: the Queries audit page, the How-To on editing a graph in Neovim, the cheat sheet or book lesson on tasks, and today's journal.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
