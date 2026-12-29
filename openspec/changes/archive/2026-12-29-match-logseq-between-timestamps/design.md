## Context

[Issue #1745](https://github.com/codekiln/logseq-gardener/issues/1745) asks `lsg` to run `(between created-at …)` and `(between last-modified-at …)` as Logseq 0.10.15 does. Logseq's code at the `0.10.15` tag decides what that means:

- [`build-between-three-arg`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_dsl.cljs#L214-L229) lower-cases the key, turns `-` into `_`, and accepts only `created_at` and `last_modified_at`. It builds `[?b :block/properties ?prop] [(get ?prop "created_at") ?v] [(>= ?v start)] [(< ?v end)]`, looking the key up as a string.
- The graph parser stores block properties with keyword keys, lower-cased with `_` turned into `-`, so `created-at:: 1608968448113` becomes `{:created-at 1608968448113}` ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L204-L223)). The string lookup returns `nil`.
- Datascript 1.5.3's `>=` and `<` compare with `value-compare`; with `nil` on one side the two comparisons cannot both hold, so no block passes.
- Logseq's own test of the form is commented out ([`query_dsl_test.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/test/frontend/db/query_dsl_test.cljs#L514-L516)).
- Where blocks get the timestamps: with `:feature/enable-block-timestamps?` on, the outliner sets `:block/created-at` and `:block/updated-at` on the block entity ([`core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L57-L64)), and a `created-at::` property line sets `:block/created-at` when the file is parsed ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L601-L607)). The query reads neither attribute, only the string key in `:block/properties`, so the setting makes no difference.
- When the key is another one, or a date does not parse (a page that is not a journal), `build-between` returns `nil` and Logseq removes the clause from its `and`, `or` or `not`.

## Goals / Non-Goals

**Goals:**

- Accept every spelling and date form Logseq accepts, and return what the app returns.

**Non-Goals:**

- Match blocks whose `created-at::` or `last-modified-at::` falls in the range, as the form's authors seem to have meant. That would differ from Logseq; under [Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md) it would be a setting that is off by default, built when codekiln asks for it.

## Decisions

- **Match no block.** The clause evaluates to the empty set. The alternative, matching the property values, gives answers the app never shows. Keeping the warning would tell the reader `lsg` cannot do something Logseq does, which is no longer true.
- **A separate clause, `BetweenTimestamp`, keeps the key as written.** Logseq's query builder shows the key where the start date goes (`between: created-at ~ today`), and the clause text copies that.
- **Read dates as Logseq's `->timestamp` does.** It adds `now`, hours (`h`) and minutes (`n`) to the forms the two-date `between` reads. A word with another unit stays an unsupported-form error, as it is for the two-date form.
- **Drop the clause where Logseq drops it**, at parse time, so `and`, `or` and `not` see one clause fewer.

## Risks / Trade-offs

- [A later Logseq version fixes the lookup] → The change records the 0.10.15 evidence; a version bump that changes it shows up as a parity difference, and the clause's evaluation is one line to change.
- [A reader expects results] → The Logseq compatibility page says the form matches no block in Logseq 0.10.15 and why.
