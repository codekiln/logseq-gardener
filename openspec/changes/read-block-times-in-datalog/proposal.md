## Why

Logseq 0.10.15's guide to advanced queries compares a block's `:block/created-at` and `:block/updated-at` with millisecond inputs such as `:-1w-ms`, `:today-start` and `:right-now-ms`, and sorts tasks by `:block/created-at` in its examples 12 and 13 ([Advanced Queries](https://github.com/logseq/docs/blob/master/pages/Advanced%20Queries.md)). In LazyVim, `gr` in such a `#+BEGIN_QUERY` block and `\jn` for such a default query show a warning that names the attribute or the input. [Issue #1896](https://github.com/codekiln/logseq-gardener/issues/1896) is the next gap in the Queries area after [PR #1897](https://github.com/codekiln/logseq-gardener/pull/1897).

## What Changes

- A Datalog query can read a block's `:block/created-at` and `:block/updated-at`: the whole number in its `created-at::` or `updated-at::` property, as Logseq reads it. A pulled block holds them, so a transform can sort by them.
- The millisecond inputs resolve as Logseq resolves them, to local times: `:right-now-ms`, `:start-of-today-ms`, `:end-of-today-ms`, `:today-start`, `:today-end`, `:today-HHMM` and its longer forms, `:+7d-ms`, `:-1w-start`, `:-1m-1200` and the like, and the older `:7d-before-ms` and `:7d-after-ms`.
- `lsg lsp` gives the query engine the current time and the local time zone, so a time such as the start of a day a week ago follows daylight saving time.
- The example of an attribute `lsg` can't read becomes `:block/uuid`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-advanced-queries`: the subset gains `:block/created-at` and `:block/updated-at`, a pulled block holds them, and the millisecond inputs resolve to local times.
- `garden-queries`: the example of a form outside the subset becomes `:block/uuid`.
- `garden-index`: the example of a default query `lsg` can't run becomes `:block/uuid`.
- `language-server`: `gr` and `lsg.nowAndNext` use `:block/uuid` as the example of a query they can't run.

## Impact

- `crates/logseq-gardener-sdk/src/query_datalog.rs`: the two attributes, the pulled block, and the millisecond inputs.
- `crates/logseq-gardener-sdk/src/index/`: a local clock that the query index holds and hands to each Datalog query.
- `crates/logseq-gardener-lsp/src/clock.rs` and `server.rs`: the operating system's clock and time zone, given to the query index.
- Docs: the Queries audit row and gap table, the compatibility page, and today's journal.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
