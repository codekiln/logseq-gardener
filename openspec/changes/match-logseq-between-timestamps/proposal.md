## Why

Logseq's simple query language lets `between` take a timestamp key before its dates, as in `(between created-at -7d today)`. `lsg` refused that form with an unsupported-form warning, so a reader who copied such a query from Logseq got a warning where Logseq gives an answer. Reading Logseq 0.10.15's code shows that the answer is always empty in a file graph: Logseq looks the key up as a string in a property map whose keys are keywords, and its own test for the form is commented out. Parity with the app means `lsg` should accept the form and match what the app matches, which is no block. The design's Context holds the evidence and the option of matching the property values instead.

## What Changes

- `(between created-at A B)` and `(between last-modified-at A B)` parse, in any letter case and with `_` or `-`, with every date Logseq's `->timestamp` reads: `today`, `yesterday`, `tomorrow`, `now`, a journal page reference, and ±N `y`, `m`, `w`, `d`, `h` or `n`.
- The clause matches no block, as in Logseq 0.10.15, so `not` around it matches every block.
- Logseq drops the clause, which then filters nothing, when the key is another one or a date is a page that is not a journal; `lsg` does the same.
- The query builder row shows the clause as Logseq does: `between: created-at ~ today`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-queries`: `between` takes a timestamp key, and the unsupported-form scenario uses another form.

## Impact

- `crates/logseq-gardener-sdk/src/query.rs`: a `BetweenTimestamp` clause, its parser and its evaluation.
- The Queries pages of the audit and of Logseq compatibility in `logseq-gardener-docs`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
