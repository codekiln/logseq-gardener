## Context

The Datalog engine in `query_datalog.rs` resolves a query's `:inputs` against an `InputContext` that holds today's date, the query's page and its own block. It refuses every input Logseq resolves to milliseconds, because only the date reaches it. It refuses `:block/created-at` and `:block/updated-at` as attributes outside the subset.

How Logseq 0.10.15 handles what this change adds:

| Form | What Logseq does | Source |
|---|---|---|
| `:block/created-at`, `:block/updated-at` on a block | the block's `created-at::` or `updated-at::` property when its value is a whole number, written only when `:feature/enable-block-timestamps?` is on | [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L601-L607), [`text.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/text.cljs#L87-L98), [`outliner/core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L146) |
| a property key | lower case, with `_` and spaces turned into `-`, so `created_at::` is `created-at` | [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L210-L216) |
| `:block/created-at` on a page | the time Logseq first indexed the page, or a journal's date | [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L319-L322), [`common.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/common.cljs#L47-L65) |
| `:right-now-ms` | the current time in milliseconds since the Unix epoch | [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L115-L116) |
| `:start-of-today-ms`, `:end-of-today-ms`, `:today-start`, `:today-end`, `:today-HH`, `:today-HHMM`, `:today-HHMMSS`, `:today-HHMMSSmmm` | today at that local time, each part capped at its largest value | [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L53-L74), [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L118-L125) |
| `:+Nd-ms`, `:-Nw-start`, `:-Nm-end`, `:+Ny-HHMM` and the like | the date that far from today at that local time; `-ms` is the start of the day for `-` and its last millisecond for `+` | [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L133-L139) |
| `:Nd-before-ms`, `:Nd-after-ms` | `:-Nd-ms` and `:+Nd-ms` | [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L25-L29), [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L141-L144) |

Logseq sets the time with JavaScript's `Date.setHours`, which reads the local time zone on the day it sets, so the start of a day before a change to daylight saving time has that day's offset.

Neither of codekiln's gardens holds a `created-at::` property or a millisecond input (searched on 2026-12-29), so the guide's examples that sort slipping and stalled tasks by creation time, and its list of inputs, are the test cases.

This change modifies requirements that `run-datalog-find-values-and-parent` also modified. That change's cleanup ([Issue #1921](https://github.com/codekiln/logseq-gardener/issues/1921)) synced them into the main specs, and this change's deltas start from the synced text.

## Goals / Non-Goals

**Goals:**

- Read `:block/created-at` and `:block/updated-at` on blocks, in clauses and in pulled blocks, as Logseq reads them from a file.
- Resolve every millisecond input Logseq resolves, to the same local time.

**Non-Goals:**

- `:block/created-at` and `:block/updated-at` on pages. Logseq fills them from when it first indexed a page, which no file records, so a query over them could not give the same answer twice. A page variable that reads them finds nothing.
- The simple query `(between created-at …)`, which matches no block in Logseq 0.10.15, as the `garden-queries` spec already says.
- Writing `created-at::` and `updated-at::` when a block changes, which is Logseq's `:feature/enable-block-timestamps?` setting.
- Millisecond inputs on the published site, which runs no query with `:inputs`.

## Decisions

### Read the times from the block's typed properties

A block's `:block/created-at` is the `:created-at` value of the same typed property map that `:block/properties` gives, when that value is a number. The map already lowers the key's case, turns `_` into `-`, and types a value of digits as a number, as Logseq does. A value with anything but digits stays text and gives no time, as Logseq gives none.

Considered: new `DatalogSource` methods for each time. Every source already gives the properties, so the engine reads them in one place.

### Let a transform read every key of a pulled block

The transform language refuses a `:block/…` keyword it doesn't list, so a misspelled key fails loudly instead of reading nothing. Its list had the content, marker, priority, page and journal day, so the guide's `(get h :block/created-at)` failed to read, and so did `:block/parent`, `:block/scheduled` and `:block/deadline`, which earlier changes added to the pulled block. The list now holds every key a pulled block holds.

### The query index holds a local clock

A trait `LocalClock` in the SDK answers the current time in milliseconds and the milliseconds of a local date and time of day. `QueryIndex` holds one and hands it to `InputContext`. Its default reads the system time and treats local time as UTC, so the SDK needs no platform code and tests can set a fixed clock. `lsg lsp` gives its `QueryIndex` a clock that uses the operating system's time zone: on Unix, `mktime`, which decides whether daylight saving time applies on the date, as `clock.rs` already does for the next midnight; elsewhere, today's offset from UTC.

Considered: replacing every `today: JournalDate` parameter with a clock. Many functions take today for simple queries and journals, and only the Datalog inputs need the time of day. Considered: a fixed offset from UTC in `InputContext`. A week back across a change to daylight saving time would be an hour off from Logseq.

### Resolve the inputs by Logseq's own patterns

`resolve_keyword` keeps its order and replaces each `return None` for a millisecond input with the time. `:today-HH…` and `:±N<unit>-HH…` pad the digits to nine with zeros and cap the hour at 23, the minute and second at 59 and the millisecond at 999, as `get-ts-units` does. The inputs Logseq can't resolve, such as `:+7` and `:+7d-`, stay unsupported-form errors.

### Pick a new example of a form outside the subset

Specs and tests that showed a query `lsg` can't run used `:block/created-at`. They now use `:block/uuid`, an attribute the subset still leaves out.

## Risks / Trade-offs

- [A garden whose blocks carry `created-at::` written by hand in another form, such as a date] → The value is text, so the block has no time, as in Logseq.
- [An input that moves today by more than a million days, weeks, months or years, such as `:+200000000000d-ms`] → It is an unsupported-form error naming the input, so no date arithmetic overflows. Logseq's own dates are invalid long before that.
- [A time on a day the clocks skip, such as 02:30 on the day daylight saving starts] → `mktime` moves it forward, as `Date.setHours` does.
- [The clock's date and the `today` passed beside it differ for a query run across midnight] → The two are read a moment apart; a query run again shows the new day.
