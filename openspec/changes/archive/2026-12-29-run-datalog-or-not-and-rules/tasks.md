## 1. Engine

- [x] 1.1 Read `%` in `:in`, and parse the Datalog `:query` in `parse_advanced` after the whole map, with its `:rules` and `:inputs`; make `resolve_inputs` skip the rules input
- [x] 1.2 Expand rule calls on the forms: user rules from `:rules` or `%`, Logseq's built-in query rules by name, recursion as an unsupported-form error
- [x] 1.3 Parse `and`, `or`, `or-join`, `not` and `not-join` with their own variable scopes and binding checks; extend kind inference into them
- [x] 1.4 Run `or` and `not` over the whole tuple list
- [x] 1.5 Add `missing?`, `get` as a test, `str` as a binding, the `clojure.string` tests, and ClojureScript's `contains?` in clauses
- [x] 1.6 Unit tests for each scenario in the `garden-advanced-queries` delta

## 2. Callers

- [x] 2.1 Remove the editor's `:rules` refusal; keep the publisher's
- [x] 2.2 Make the editor's message for a form it can't run say `lsg doesn't run … yet`, not that the published site doesn't support it
- [x] 2.3 Update the index and LSP tests whose "can't run" examples used `or` or `not`, and add the new scenarios

## 3. Docs and try

- [x] 3.1 Update the Queries audit rows and gap table, the `\jn` key page, the How-To on editing a graph in Neovim and the compatibility page
- [x] 3.2 Add today's journal entry
- [x] 3.3 Try `gr` and `\jn` with `mise run nvim:try` on logseq-encode-garden with the guide's examples
