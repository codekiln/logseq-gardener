## Why

Logseq 0.10.15's own guide to advanced queries builds most of its examples from rules, such as `(task ?b #{"TODO"})`, `(between ?b ?start ?today)` and `(page-ref ?b ?tag)`, and from `or` and `not` ([Advanced Queries](https://github.com/logseq/docs/blob/master/pages/Advanced%20Queries.md)). Logseq adds those rules to a query that calls them, and runs `or`, `not` and rules a map passes with `:rules` ([`query_custom.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_custom.cljs#L25-L57), [`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L94-L106)). In LazyVim, `gr` in such a `#+BEGIN_QUERY` block and `\jn` for such a default query show a warning instead of results. [PR #1831](https://github.com/codekiln/logseq-gardener/pull/1831) taught the Datalog engine about blocks and left these forms for [Issue #1835](https://github.com/codekiln/logseq-gardener/issues/1835).

## What Changes

- The Datalog subset reads `(and …)`, `(or …)`, `(or-join [?a …] …)`, `(not …)` and `(not-join [?a …] …)`, and runs them as Datascript does.
- A query can call rules: those in the map's `:rules`, those in the `:inputs` value that `%` in `:in` names, and Logseq's built-in query rules (`task`, `priority`, `between`, `page`, `page-ref`, `property`, `has-property`, `page-property`, `has-page-property`, `block-content`), which `lsg` adds when the query calls them, as Logseq does. A rule that calls itself, directly or through another rule, stays an unsupported-form error.
- The subset gains the predicates `[(missing? $ ?e :attribute)]`, `[(clojure.string/includes? a b)]`, `[(clojure.string/starts-with? a b)]` and `[(clojure.string/ends-with? a b)]`, a `[(get ?m :key)]` used as a test, and the binding `[(str ?x) ?s]`, which the built-in rules and the guide's examples use.
- `gr` and `\jn` list the results of such queries instead of a warning.
- A query `gr` can't run says `lsg doesn't run the query form … yet`, where it said the published site does not support the form.
- The published site keeps refusing `:inputs` and `:rules`, and now runs `or`, `not` and Logseq's built-in rules in a query over pages, such as `(page-property ?p :type "book")`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-advanced-queries`: the Datalog subset gains `and`, `or`, `or-join`, `not`, `not-join`, rules and the new predicates; `:rules` is no longer an error when a query runs over the garden.
- `garden-queries`: the example of a form outside the subset becomes an attribute the subset doesn't read, since `or` now runs.
- `garden-index`: the example of a default query `lsg` can't run uses such an attribute instead of `or`.
- `language-server`: the examples of a query `gr` and `\jn` can't run use such an attribute instead of `not` and `or`.

## Impact

- `crates/logseq-gardener-sdk/src/query_datalog.rs`: the new clauses, rule expansion, Logseq's built-in rules and the new predicates.
- `crates/logseq-gardener-sdk/src/query.rs`: `parse_advanced` reads the `:query` with the map's `:rules` and `:inputs`.
- `crates/logseq-gardener-sdk/src/query_advanced.rs`: the editor runs a query with `:rules`; the rules input is not resolved as a value.
- Docs: the Queries audit rows and gap table, the `\jn` key page, the How-To on editing a graph in Neovim, and today's journal.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
