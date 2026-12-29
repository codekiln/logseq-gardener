## Context

The Datalog engine in `query_datalog.rs` runs a query to a set of bindings and answers with the pages and blocks the pulled variable names. `run_datalog` turns those into page rows and block maps for the `:result-transform`, and the index turns the transform's result into `QueryMatches::Pages` or `QueryMatches::Blocks`, which the query view, `gr`, `\jn` and the query results command show.

How Logseq 0.10.15 handles what this change adds:

| Form | What Logseq does | Source |
|---|---|---|
| `:find ?x`, `:find ?x (count ?y)` | Datascript keeps each distinct tuple of the `:find` variables, groups by the plain ones, and aggregates each group; Logseq flattens the tuples | [Datascript 1.5.3 `query.cljc`](https://github.com/tonsky/datascript/blob/1.5.3/src/datascript/query.cljc), [`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L33-L56) |
| a result that is no block or page | shown as a list, each item written by `str` | [`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L102-L111) |
| `:block/parent` | the block a block is indented under, or its page | [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L700-L766) |
| `:current-block`, `:parent-block` | the `:db/id` of the query's block or its parent; the keyword itself with no block | [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L98-L104) |

Neither of codekiln's gardens holds an advanced query with these forms (searched on 2026-12-29), so the guide's examples 5, 6, 18 and 19 are the test cases.

This change modifies two requirements that `read-dates-tags-namespace-in-datalog` also modified. That change's cleanup ([Issue #1892](https://github.com/codekiln/logseq-gardener/issues/1892)) synced them into the main specs first, and this change's deltas start from the synced text.

## Goals / Non-Goals

**Goals:**

- Run the guide's examples 5, 6, 18 and 19 in `gr`, `\jn` and the query view, as Logseq shows them.
- Show any result that is no block or page as text, so a transform such as `(map :block/content result)` shows what Logseq shows.

**Non-Goals:**

- `:block/created-at`, `:block/updated-at` and the millisecond inputs, which need the local time and offset threaded through the index. [Issue #1896](https://github.com/codekiln/logseq-gardener/issues/1896) tracks them.
- `:with`, the find specs `?x .`, `[?x ...]` and `[?x ?y]`, a pull pattern other than `[*]`, and a pull beside other `:find` elements.
- Datascript's other aggregates, such as `median`, `distinct` and `sample`, and custom aggregate functions.

## Decisions

### Answer a query with entities or values

`DatalogQuery::run` answers with an enum: the pages and blocks of a pull, as now, or the flattened values of a `:find` of variables and aggregates. Both callers, `run_datalog` and `run_advanced`, already build a `Value` vector for the transform, so values join that path unchanged.

Considered: running value queries through a separate function. Both shapes share clause evaluation; only the last step differs.

### Order tuples by `compare`

Datascript returns a set, whose order in Logseq is its hash order, which no user can rely on. `lsg` sorts the tuples with the transform language's `compare` and falls back to `pr-str` order for values `compare` can't order, so the same garden gives the same list every time and names sort alphabetically.

### The first result decides how the editor shows a result

After the transform, a block map first means blocks, a page row first means pages, and anything else means values, as Logseq's `custom-query-inner` decides. A new `QueryMatches::Values(Vec<String>)` carries the text of each value. The query view shows each as a line with no place, `\jn` as an item with no location, as it already shows a query it can't run, and the query results command refuses values as it refuses pages.

### `gr` shows values in a message

`textDocument/references` can only answer locations. For values it answers none and sends an info message with the values, one per line, so the person sees the answer where `gr` was pressed.

Considered: an error. The query ran; an error would say it failed.

Trying it in LazyVim showed that no server message reached the person: the noice.nvim that LazyVim pins sets `vim.lsp.handlers["window/showMessage"]` to `M._on_message`, which its module never defines. The plugin's client config now has its own handler, which calls `vim.notify`, so `lsg lsp`'s messages show whatever replaces the global handler.

### `:block/parent` reads the outline the index already has

The garden source's `block_parent` gives a block's parent block; a block without one gets its page. The by-value index a scan builds for a bound page variable works for any entity number, so it also serves `:block/parent` with a bound parent. The variable a `:block/parent` pattern binds is an entity of either kind, so it marks no kind.

### The query's own block names `:current-block`

`datalog_in` already finds the query's own block to leave it out of the result. The same block number resolves `:current-block`, and its parent resolves `:parent-block`. A default query has no block, so the inputs stay keywords, as Logseq leaves them.

## Risks / Trade-offs

- [A transform that returns a mix, such as a block and then a string] → The first result decides, as in Logseq; later results of another kind are dropped from a block or page list, as today.
- [A long value list in a `gr` message] → The message holds what the query view holds; a long list is rare for a count or a set of names.
