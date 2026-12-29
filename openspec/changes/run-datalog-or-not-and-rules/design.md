## Context

[PR #1831 · run an advanced Datalog query over blocks](https://github.com/codekiln/logseq-gardener/pull/1831) changed `query_datalog.rs` to keep a list of bindings, each a value for each variable: each clause reads the list and returns a longer or shorter one. Clauses run in order, and the parser rejects a function that reads a variable no earlier clause binds. `parse_advanced` reads `:query` as soon as it meets the key, before it has seen `:rules` or `:inputs`.

What Logseq 0.10.15 adds to a query before Datascript runs it:

| Step | Where |
|---|---|
| `:rules` becomes the last input, after the resolved `:inputs` | [`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L94-L106) |
| A built-in rule named anywhere in `:where` is added, with `%` added to `:in` when it is missing | [`query_custom.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_custom.cljs#L25-L57), [`datalog.cljc`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/datalog.cljc#L4-L13) |
| The built-in rules' text | [`rules.cljc`](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc#L68-L159) |

Neither of codekiln's gardens holds an advanced query with `or`, `not` or rules (searched on 2026-12-29). Logseq's guide to advanced queries does, in most of its examples, so its examples are the test cases.

## Goals / Non-Goals

**Goals:**

- Run the guide's examples that read only attributes the subset already has: `task`, `between`, `page-ref`, `property`, `block-content`, `or`, `not` and rules from `:rules` or `%`.
- Keep a query's cost bounded by the meter.

**Non-Goals:**

- Recursive rules. No garden or guide example uses one, and none of Logseq's built-in query rules is recursive.
- New attributes such as `:block/scheduled`, `:block/deadline`, `:block/tags` and `:block/namespace`; a built-in rule that reads one fails naming the attribute. [Issue #1865 · Read scheduled, deadline, tags and namespace in an advanced Datalog query](https://github.com/codekiln/logseq-gardener/issues/1865) tracks them.
- `:inputs` and `:rules` on the published site, which still refuses them.

## Decisions

### Expand a rule call into an `or` of its bodies when the query is read

A rule call becomes `(or (and body₁) (and body₂) …)` over the rule's definitions of that name and arity, with each head variable replaced by the call's argument and each other variable renamed to a name no query can write. The expansion happens on the forms, before the clauses are parsed, so a literal argument such as `#{"TODO"}` lands where the body uses it and the existing checks for bound variables, attributes and kinds see the expanded clauses. A rule met again while it is being expanded is recursive and fails naming the rule.

Considered: running rules while the query runs, repeating until no new binding appears, as Datascript does. It would run recursive rules, which nothing needs yet, and would need its own check of which variables are bound.

### Give `or-join`, `not-join` and rule bodies their own variables by renaming

A variable that a scope does not share with the query gets a fresh name and slot. The tuples keep one slot list, and `or-join` becomes an `or` whose branches happen to share only the join variables. After an `or`, a variable counts as bound when every branch binds it.

### Run `not` and `or` over the whole list of tuples

`or` runs each branch over all bindings and joins the outputs. `not` numbers each binding in a variable of the engine's own, which no query can name, runs its clauses over all of them, and keeps the tuples whose number no output holds. A pattern inside reads its scan of the garden once per clause, as it does at the top level, instead of once per tuple.

### Read `:query` after the whole map

`parse_advanced` keeps the `:query`, `:rules` and `:inputs` forms and parses the Datalog query after the loop, so a map that writes `:rules` after `:query`, as the guide does, reads. The query records which input `%` names, and `resolve_inputs` skips that one.

### Copy the built-in rules as text

The rules are an EDN string copied from `rules.cljc` at 0.10.15, read with the same reader as a query. A rule joins a query when its name appears as a symbol anywhere in the `:where`, as Logseq's `find-rules-in-where` decides.

### A `missing?` test on `:block/name` makes a variable a block

Every page has `:block/name`, so `[(missing? $ ?b :block/name)]` in the `property` and `has-property` rules means `?b` is a block. Without this, `[?b :block/properties ?prop]` would keep `?b` a page, and the rule would match nothing.

### `contains?` in a clause follows ClojureScript

The `property` rule tests `(contains? ?v ?val)` on a value that is often a string. ClojureScript answers `false`; the `:result-transform` language throws, by an earlier decision. A clause calls `contains?` through a wrapper that answers `false` for a string, number or boolean, and the transform language keeps its behavior.

### A pattern reads the entities that have its attribute

A scan for `:block/marker` reads blocks and one for `:block/name` reads pages, whatever the variable is elsewhere in the query, so `(or [?e :block/name "work"] [?e :block/marker "TODO"])` finds both, as Datascript does. Only `:block/properties`, which both have, needs the variable's kind. What a `not` reads decides no variable's kind, because a `not` tests that something is absent.

### `or` does not check that its branches use the same variables

Datascript rejects an `or` whose branches bind different variables. The engine runs it, binding what each branch binds. A query Datascript rejects is a user error that Logseq shows as an error; running it is the smaller surprise in an editor that has no Datascript error to copy.

## Risks / Trade-offs

- [A rule's expansion repeats its body at every call] → Bodies are a few clauses, the built-in rules call no rule, and the meter bounds the run.
- [`or` keeps a tuple once per branch that holds, where Datascript keeps a set] → The result is a set of entities, so duplicates cost steps but never change the answer.
- [A rule's variables get names of their own] → A message drops the number the engine adds, so it names `?prop`, as the rule wrote it, at the rule call's offset.
