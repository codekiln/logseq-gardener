## Context

`lsg`'s Datalog engine (`query_datalog.rs`) was written for the publisher. It filters one page variable clause by clause, so it cannot join a block to its page, and it rejects `:in`. The editor reuses it for `gr` and for `\jn`. NOW and NEXT work in `\jn` only because `index/now_next.rs` builds the two lists by hand and `shipped_list` recognises the template's text.

What a block query needs, taken from Logseq 0.10.15:

| Need | Where Logseq does it |
|---|---|
| `:inputs` such as `:14d`, `:today`, `:7d-after`, `:query-page` | [`db.cljs` `resolve-input`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L75-L160) |
| Own block removed, `:block/page` pulled, transform, children removed | [`result.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query/result.cljs#L57-L80), [`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L32-L56) |
| Blocks listed under the query | [`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L146-L163) |
| The NOW and NEXT queries | [`config.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L206-L241) |

Attributes chosen: those Logseq's template uses (`:block/marker`, `:block/page`, `:block/journal?`, `:block/journal-day`, `:block/priority`) plus those common task and link queries use (`:block/content`, `:block/refs`, `:block/path-refs`, `:block/properties`). A survey of codekiln's two gardens on 2026-12-29 found no other block attribute.

Other sessions work on queries at the same time: [PR #1812 · show a query's results under it](https://github.com/codekiln/logseq-gardener/pull/1812) calls `datalog_matches` and will show blocks once this lands; [PR #1823 · between created-at](https://github.com/codekiln/logseq-gardener/pull/1823) changes only the simple language.

## Goals / Non-Goals

**Goals:**

- Run Logseq's NOW and NEXT, and queries shaped like them, through one engine, in `gr` and in `\jn`.
- Keep the publisher's page queries returning the same rows, in the same order.

**Non-Goals:**

- Support `or`, `not`, `not-join` and `:rules` in the Datalog subset: [Issue #1835 · Run or, not and :rules in an advanced Datalog query, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1835).
- Run Datalog over blocks on the published site, where a block result needs its own rendering.

## Decisions

### A join over binding tuples, with entities as numbers

The engine keeps a list of binding tuples and runs each clause over every tuple, as Datascript does. An entity is a number, its `:db/id`, so `[?b :block/page ?p]` binds `?p` to the page's number and `[?p :block/journal? true]` looks it up. A data pattern whose subject is unbound scans the entities that have the attribute; a later pattern on a bound subject reads that one entity. Each clause charges the meter once per tuple, so a cross product hits the step limit and fails with a message instead of hanging.

Considered: extending the one-variable filter with a special case for `:block/page`. It would not handle `:block/refs` joins or a query that starts from the page.

### A variable's kind comes from its patterns

A variable is a page when a page attribute names it as subject or `:block/page`, `:block/refs` or `:block/path-refs` binds it, and a block when a block attribute names it as subject. `:block/properties` alone keeps a variable a page, as the engine does today, so the gitpa query keeps its rows. A variable that is both matches nothing, as Datascript would return nothing.

### Blocks reach the transform as maps; pages stay rows

A pulled block is a `Value::Map` of the keys Logseq's `pull [*]` gives that the subset can fill, with `:block/page` as Logseq's `with-pages` writes it. A page stays a `Value::Row`, so the publisher's transforms and views see what they saw before. The editor maps a result back to a block by its `:db/id`. The function language, which rejected every `:block/…` keyword but a page row's three when it read a function, now also accepts the keys of a block's map, so the template's `(get h :block/priority "Z")` reads; `:db/id` stays rejected there.

### Build the block source once per query, and cheaply

On codekiln's encode garden on 2026-12-29, the first draft took about 400 ms a query, most of it cloning each block's references. The source now reads the pages a block names from the reference index's list of linked pages and numbers blocks by document offset, which brings a query to about 90 ms, of which about 60 ms is the `QueryGraph` a simple query also builds.

### Block facts come from `QueryGraph`

`QueryGraph` already reads each block's marker, priority, properties, text, refs, path refs and parent for the simple language. The engine reads blocks through it, so a block means the same thing to both languages. The garden index builds the graph once per query, as `evaluate_query` does.

### Order before the transform: path order, then source order

Datascript returns a set, so Logseq's order before a transform has no rule to copy. Path order then source order is what `\jn`'s NOW and NEXT already promise, so running them through the engine keeps their order.

### NOW and NEXT run as queries

With the engine able to run them, `now_next.rs`'s hand-built lists and `shipped_list` go; `SHIPPED_QUERIES` stays as the queries a garden without a config gets. The existing NOW and NEXT tests stay and now test the engine.

### The publisher refuses a block query by name

`run_advanced` checks the query's pulled variable and, for a block, fails with a message naming the first block attribute, so the published `Query failed:` line still names `:block/marker`.

## Risks / Trade-offs

- [A large garden makes a scan of every block slow] → A pattern with an unbound subject reads every block once, and a pattern whose page is already bound reads only that page's blocks. The meter bounds the work, so a query that grows too large stops with an error instead of hanging the server.
- [`:block/refs` names only pages, where Logseq also names blocks a `((uuid))` points to] → Recorded in the requirement; a query that joins refs to blocks finds nothing.
- [The publisher reads no journal dates, so `:block/journal?` is `false` for every published page] → The publisher refuses a query over blocks, and a page query on journals is rare; giving the publisher journal dates can come with Datalog over blocks on the site.
- [Result order differs from Logseq's for a query with no transform] → Logseq's own order is a set's order, so no order matches it reliably; path order is stable.
