## Purpose

Define how the SDK reads and runs an advanced query's Datalog `:query`, `:result-transform` and `:view` over the published pages while the site builds, so the publisher can write the result into the page with no script in the browser.

## Requirements

### Requirement: Read a Datalog subset over pages

The SDK SHALL read a `:query` of the form `[:find … :in $ ?a … % :where …]`, where `:in` is optional and names the `$` source, then one variable for each of the map's `:inputs`, and `%` at most once for a value that holds rules. `:find` SHALL be `(pull ?x [*])` alone, or one or more of a variable `?x` and an aggregate `(count ?x)`, `(count-distinct ?x)`, `(sum ?x)`, `(avg ?x)`, `(min ?x)` or `(max ?x)`, as the requirement on values and aggregates says. Its clauses SHALL be data patterns `[?e :attribute]` or `[?e :attribute v]`, where `?e` is a variable or the wildcard `_`, and `v` is a variable, a literal or `_`; binding clauses `[(get ?m :key) ?out]` and `[(str a) ?out]`; predicate clauses `[(contains? a b)]`, `[(= a b)]`, `[(not= a b)]`, `[(< a b)]`, `[(> a b)]`, `[(<= a b)]`, `[(>= a b)]`, `[(get ?m :key)]`, `[(missing? $ ?e :attribute)]`, `[(clojure.string/includes? a b)]`, `[(clojure.string/starts-with? a b)]` and `[(clojure.string/ends-with? a b)]` over bound variables and literals, a literal set such as `#{"NOW" "DOING"}` included; the combining clauses `(and …)`, `(or …)`, `(or-join [?a …] …)`, `(not …)` and `(not-join [?a …] …)`; and rule calls `(name a …)`. The attributes SHALL be the page attributes `:block/name`, `:block/original-name`, `:block/journal?`, `:block/journal-day`, `:block/tags` and `:block/namespace`; the block attributes `:block/marker`, `:block/priority`, `:block/content`, `:block/page`, `:block/parent`, `:block/refs`, `:block/path-refs`, `:block/scheduled`, `:block/deadline`, `:block/created-at` and `:block/updated-at`; and `:block/properties`, which belongs to a page unless the same variable has a block attribute or a `missing?` test on `:block/name` or `:block/original-name` outside a `not`. A clause that reads an unbound variable, a `:find` variable no clause binds, a `not` none of whose variables is bound before it, and a `not-join` whose join variables are not all bound before it SHALL be parse errors. Any other attribute, clause, `:find` shape, `:with`, a call to a rule the query has not been given, or a rule that calls itself, directly or through another rule, SHALL be an unsupported-form error naming the form and its byte offset.

#### Scenario: Gitpa-form query
- **WHEN** the SDK reads a query with the clauses `[?p :block/name]`, `[?p :block/properties ?props]`, `[(get ?props :kind) ?kinds]`, `[(contains? ?kinds "Kind/A")]`, `[(get ?props :public) ?public]` and `[(= ?public true)]`
- **THEN** it returns a runnable query over pages

#### Scenario: Unbound variable
- **WHEN** the SDK reads a query whose first clause is `[(get ?props :kind) ?kinds]`
- **THEN** it returns a parse error naming `?props`

#### Scenario: Block attribute
- **WHEN** the SDK reads a query with the clause `[?b :block/marker ?m]`
- **THEN** it returns a runnable query over blocks

#### Scenario: Logseq's NOW template
- **WHEN** the SDK reads the NOW query that Logseq 0.10.15 writes into a new graph's `config.edn`, with `:in $ ?start ?today` and the clauses `[?h :block/marker ?marker]`, `[(contains? #{"NOW" "DOING"} ?marker)]`, `[?h :block/page ?p]`, `[?p :block/journal? true]`, `[?p :block/journal-day ?d]`, `[(>= ?d ?start)]` and `[(<= ?d ?today)]`
- **THEN** it returns a runnable query over blocks with two inputs

#### Scenario: Planning dates, tags and namespaces
- **WHEN** the SDK reads a query with the clauses `[?b :block/scheduled ?d]`, `[?p :block/tags ?t]`, `[?p :block/namespace ?parent]` and `[_ :block/tags ?tag]`
- **THEN** it returns a runnable query in which `?b` is a block and `?p`, `?t`, `?parent` and `?tag` are pages

#### Scenario: Values and a count
- **WHEN** the SDK reads `[:find ?name (count ?b) :where [?b :block/page ?p] [?p :block/name ?name]]`
- **THEN** it returns a runnable query that finds values

#### Scenario: A find shape outside the subset
- **WHEN** the SDK reads `[:find (median ?d) :where [?p :block/journal-day ?d]]`
- **THEN** it returns an unsupported-form error naming `median`

#### Scenario: A form outside the subset
- **WHEN** the SDK reads a query with the clause `[?b :block/uuid ?u]`
- **THEN** it returns an unsupported-form error naming `:block/uuid`

#### Scenario: Creation and update times
- **WHEN** the SDK reads a query with the clauses `[?b :block/created-at ?c]` and `[?b :block/updated-at ?u]`
- **THEN** it returns a runnable query over blocks

#### Scenario: A rule the query was not given
- **WHEN** the SDK reads a query that calls `(starts-with ?b "https://")` and the map has no `:rules`
- **THEN** it returns an unsupported-form error naming `starts-with`

#### Scenario: A rule that calls itself
- **WHEN** the map's `:rules` defines `(ancestor ?a ?b)` with a body that calls `(ancestor ?c ?b)`, and the query calls `ancestor`
- **THEN** it returns an unsupported-form error naming `ancestor`

#### Scenario: A not with nothing bound
- **WHEN** the SDK reads a query whose first clause is `(not [?b :block/marker "DONE"])`
- **THEN** it returns a parse error naming `not`

### Requirement: Run a Datalog query over blocks

Logseq 0.10.15 runs an advanced query's `:query` over its database, resolves each of the map's `:inputs` first ([`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L19-L30), [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L75-L160)), removes the query's own block, gives each block its page as `:db/id`, `:block/name`, `:block/original-name` and `:block/journal-day`, runs the `:result-transform`, and then, unless the map sets `:remove-block-children? false`, leaves out a block whose parent is in the result ([`result.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query/result.cljs#L57-L80), [`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs)). It lists the blocks under the query when the first result is a block, the pages when it is a page, and otherwise each result as text ([`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L44-L118)).

The SDK SHALL run a Datalog query in the subset over the pages and blocks of the selected visible documents the same way, with these values:

- `:block/journal?` SHALL be `true` for a journal page and `false` for any other page; `:block/journal-day` SHALL be a journal's date as the number `yyyyMMdd`.
- `:block/scheduled` and `:block/deadline` SHALL be the date of the block's last `SCHEDULED: <…>` or `DEADLINE: <…>` line as the number `yyyyMMdd`, each absent when the block has none, as the requirement on planning dates, tags and namespaces says.
- `:block/marker` SHALL be a block's task marker in upper case and `:block/priority` its priority letter, each absent when the block has none. `:block/content` SHALL be the block's own text after its bullet. `:block/page` SHALL be the block's page, and `:block/parent` its parent, as the requirement on a block's parent says. `:block/refs` SHALL be the pages the block names and `:block/path-refs` those of the block and its ancestors, with its page, as the simple query evaluator reads them. `:block/properties` SHALL be the block's properties, typed as a page's are, and absent when it has none. `:block/created-at` and `:block/updated-at` SHALL be the block's times, as the requirement on creation and update times says.
- Each input SHALL resolve as Logseq resolves it: `:today`, `:yesterday` and `:tomorrow` to a `yyyyMMdd` number; `:+Nd`, `:-Nd`, `:+Nw`, `:-Nm`, `:+Ny` and the like, and the older `:Nd`, `:Nd-before` and `:Nd-after`, to the date that far from today, months clamped to the month's last day; `:query-page` to the lower-case name of the query's page; `:current-page` to the lower-case name of the query's page, or of today's journal for a query with no page; `:current-block` to the query's own block and `:parent-block` to that block's parent, each as its `:db/id`, and each the keyword itself for a query with no block; and an input Logseq resolves to milliseconds to the local time that the requirement on millisecond inputs gives. A string that is a page reference, such as `"[[Work]]"`, SHALL resolve to the page's lower-case name, `"work"`. Any other string, number or boolean SHALL pass through, and a keyword Logseq does not resolve SHALL stay a keyword. An input that Logseq's dispatch reads as a time but can't resolve, such as `:+7d-`, SHALL be an unsupported-form error naming it. The value that `%` names, from `:inputs` or `:rules`, SHALL hold rules and SHALL not resolve as an input.
- Before the transform, blocks SHALL come in path order and then source order, and pages in lower-case page-name order. Each block SHALL reach the transform as a map of `:db/id`, `:block/content`, `:block/page`, `:block/parent` and, when present, `:block/marker`, `:block/priority`, `:block/scheduled`, `:block/deadline`, `:block/created-at`, `:block/updated-at` and `:block/properties`.

The SDK SHALL answer with the blocks or pages left after these steps, in the transform's order, when the first result is a block or a page, and SHALL then drop a later result that is no block or page of the garden. When the first result is neither, the SDK SHALL answer with each result's text, as the requirement on values and aggregates says. The publisher SHALL keep running Datalog only over pages: a query over blocks SHALL fail with a message that names the first block attribute it reads.

The page cases of the Logseq parity rule apply only to `:block/page`, `:block/parent`, `:block/refs` and `:block/path-refs`. `:block/page`, and `:block/parent` when it is a page, is always a page with a file, since only a file holds blocks. `:block/refs` and `:block/path-refs` name pages as the simple query evaluator resolves them, whose requirements cover the page cases. A journal without a file has no blocks, so no block query finds it.

#### Scenario: Tasks in progress
- **WHEN** the query is `[:find (pull ?b [*]) :where [?b :block/marker "DOING"]]` and `pages/Work.md` holds `- DOING Review` and `- TODO Later`
- **THEN** the result is the block `DOING Review`

#### Scenario: Relative-date inputs
- **WHEN** today is 2026-12-28, the query is Logseq's NOW template with `:inputs [:14d :today]`, and `journals/2026_12_14.md` holds `- NOW Old enough` and `journals/2026_12_13.md` holds `- NOW Too old`
- **THEN** the result holds `NOW Old enough` and leaves out `NOW Too old`

#### Scenario: A transform sorts the blocks
- **WHEN** the map's `:result-transform` is `(fn [result] (sort-by (fn [h] (get h :block/priority "Z")) result))` and the blocks are `NOW [#B] b` and then `NOW [#A] a`
- **THEN** the result is `NOW [#A] a` and then `NOW [#B] b`

#### Scenario: A transform that returns text
- **WHEN** the map's `:result-transform` is `(fn [result] (map :block/content result))` and the query finds `TODO Write` and `TODO Read`
- **THEN** the result is the values `TODO Write` and `TODO Read`

#### Scenario: A block's page
- **WHEN** the query joins `[?b :block/page ?p]` and `[?p :block/name "work"]`
- **THEN** the result holds only blocks on the page titled `Work`

#### Scenario: A child of a listed block
- **WHEN** `- TODO Parent` holds the child `- TODO Child` and the query matches both
- **THEN** the result holds `TODO Parent` only, and holds both when the map sets `:remove-block-children? false`

#### Scenario: The query's own block
- **WHEN** the query block itself starts with `TODO` and the query matches TODO blocks
- **THEN** the result leaves out the query's own block

#### Scenario: A page reference as an input
- **WHEN** the map's `:inputs` is `["[[Work]]"]` and the query compares `?name` to the input
- **THEN** the input is the string `"work"`, so it matches the page named `Work`

#### Scenario: A keyword Logseq has no rule for
- **WHEN** the map's `:inputs` is `[:today-foo]`
- **THEN** the input stays the keyword `:today-foo`

#### Scenario: An input Logseq can't resolve
- **WHEN** the map's `:inputs` is `[:+7d-]`
- **THEN** the query fails with an unsupported-form error naming `:+7d-`

#### Scenario: The publisher meets a query over blocks
- **WHEN** a published page holds a query that reads `:block/marker`
- **THEN** the publisher's `Query failed:` line names `:block/marker`

### Requirement: Run or, not and rules as Datascript does

Logseq 0.10.15 runs an advanced query with Datascript, which reads `and`, `or`, `or-join`, `not`, `not-join` and rules. Logseq passes the map's `:rules` as the last input, after the resolved `:inputs`, and, when the `:where` names one of its built-in query rules, adds that rule's definition: to the last input when `%` ends `:in` and that input is a vector, and otherwise to `:rules`, adding `%` to the end of `:in`, or `:in $ %` when there is no `:in` ([`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L94-L106), [`query_custom.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_custom.cljs#L25-L57)). The built-in rules are `page-property`, `has-page-property`, `task`, `priority`, `page-tags`, `all-page-tags`, `between`, `has-property`, `block-content`, `page`, `namespace`, `property` and `page-ref` ([`rules.cljc`](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc#L68-L159)).

The SDK SHALL take a query's rules the same way: the map's `:rules` joins the inputs after the `:inputs` values, `%` in `:in` names the input that holds the rules, and a built-in rule's name anywhere in the `:where` adds Logseq's definition of it. A query that has `:rules` but names no `%` and calls no built-in rule, and a query that calls a built-in rule with `%` before the end of `:in`, SHALL be parse errors, as Datascript rejects an input `:in` does not name. Every built-in rule's body reads only attributes in the subset, so each one runs.

The SDK SHALL run the clauses as Datascript does:

- `(and c …)` SHALL hold when every clause holds; it SHALL appear only inside `or` and `or-join`.
- `(or c …)` SHALL keep each binding once for each branch that holds for it, with the variables each branch binds.
- `(or-join [?a …] c …)` SHALL do the same with only the named variables shared with the query; the branches' other variables SHALL be their own.
- `(not c …)` SHALL drop a binding for which every clause inside holds; `(not-join [?a …] c …)` SHALL do the same with only the named variables shared.
- A rule call SHALL hold when any of the rule's definitions of that name and arity holds, with each head variable taking the call's argument, a variable or a literal, and the definition's other variables its own.
- `[(missing? $ ?e :attribute)]` SHALL hold when the entity has no value for the attribute. `[(get ?m :key)]` SHALL hold when the map has a value for the key other than `nil` and `false`. The `clojure.string` tests SHALL compare strings as written, case included, and SHALL hold for no other value. `[(str a) ?out]` SHALL bind the text of a value as ClojureScript's `str` writes it.
- `contains?` in a clause SHALL be false for a string, a number or a boolean, as ClojureScript's is, where the `:result-transform` language throws.

A data pattern SHALL read the pages or blocks that have its attribute, so a variable that a page attribute names in one branch of an `or` and a block attribute in another finds both; only `:block/properties`, which both have, SHALL read by the variable's kind. What a `not` reads SHALL not decide whether a variable is a page or a block.

Each clause SHALL charge the meter once per binding it reads, so a query whose rules multiply bindings stops at the step limit.

The rules name pages only through `:block/page`, `:block/refs`, `:block/path-refs`, `:block/tags`, `:block/namespace` and `:block/name`, so the page cases of the Logseq parity rule apply through those attributes, which the requirement on running a query over blocks covers.

#### Scenario: Tasks that are not done
- **WHEN** the query is `[:find (pull ?b [*]) :where [?b :block/marker ?m] (not [(contains? #{"DONE" "CANCELED"} ?m)])]` and `pages/Work.md` holds `- TODO Write`, `- DONE Paid` and `- CANCELED Trip`
- **THEN** the result is the block `TODO Write`

#### Scenario: Either of two markers
- **WHEN** the query is `[:find (pull ?b [*]) :where (or [?b :block/marker "TODO"] [?b :block/marker "DOING"])]` and `pages/Work.md` holds `- TODO Write`, `- DOING Review` and `- LATER Read`
- **THEN** the result is `TODO Write` and `DOING Review`

#### Scenario: Or-join with a branch of its own
- **WHEN** the query is `[:find (pull ?b [*]) :where [?b :block/content] (or-join [?b] [?b :block/marker "NOW"] (and [?b :block/refs ?p] [?p :block/name "work"]))]` and the garden holds `- NOW Draft` and `- Plan [[Work]]`
- **THEN** the result is `NOW Draft` and `Plan [[Work]]`

#### Scenario: A not-join on a page's blocks
- **WHEN** the query is `[:find (pull ?p [*]) :where [?p :block/name] (not-join [?p] [?b :block/page ?p] [?b :block/marker "TODO"])]` and `pages/Work.md` holds `- TODO Write` and `pages/Home.md` holds `- Notes`
- **THEN** the result holds `Home` and leaves out `Work`

#### Scenario: Rules from :rules
- **WHEN** the map's `:query` is `[:find (pull ?b [*]) :in $ % :where (starts-with ?b "https://")]`, its `:rules` is `[[(starts-with ?b ?substr) [?b :block/content ?content] [(clojure.string/starts-with? ?content ?substr)]]]`, and the garden holds `- https://example.com` and `- see https://example.com`
- **THEN** the result is `https://example.com`

#### Scenario: Rules as an input
- **WHEN** the map's `:query` is `[:find (pull ?b [*]) :in $ ?query % :where (block-content ?b ?query) (not-task ?b)]`, its `:inputs` is `["TODO" [[(not-task ?b) (not [?b :block/marker _])]]]`, and the garden holds `- TODO Write` and `- Rename TODO lists`
- **THEN** the result is `Rename TODO lists`

#### Scenario: Logseq's built-in rules
- **WHEN** today is 2026-12-28, the query is `[:find (pull ?b [*]) :in $ ?start ?today :where (task ?b #{"NOW" "DOING"}) (between ?b ?start ?today)]` with `:inputs [:-2w :today]`, and `journals/2026_12_20.md` holds `- NOW Draft` and `- TODO Later`
- **THEN** the result is `NOW Draft`

#### Scenario: A block property through the built-in rule
- **WHEN** the query is `[:find (pull ?b [*]) :where (property ?b :type "programming_lang")]` and `pages/Langs.md` holds a block `- Rust` with `type:: programming_lang` and a block `- Notes` with `type:: notes`
- **THEN** the result is the block `Rust`

#### Scenario: A page property through the built-in rule
- **WHEN** the query is `[:find (pull ?p [*]) :where (page-property ?p :type "book")]` and `pages/Dune.md` starts with `type:: [[book]]`
- **THEN** the result is the page `Dune`

#### Scenario: Page tags through the built-in rule
- **WHEN** the query calls `(page-tags ?p #{"sci-fi"})` and `pages/Dune.md` starts with `tags:: [[Book]], sci-fi`
- **THEN** the result is the page `Dune`

#### Scenario: A page in one branch and a block in another
- **WHEN** the query is `[:find (pull ?e [*]) :where (or [?e :block/name "work"] [?e :block/marker "TODO"])]` and `pages/Work.md` holds `- TODO Write`
- **THEN** the result holds the page `Work` and the block `TODO Write`

#### Scenario: A not that reads a block attribute
- **WHEN** the query is `[:find (pull ?p [*]) :where [?p :block/properties ?x] (not [?p :block/marker "TODO"])]` and `pages/Dune.md` starts with `type:: book`
- **THEN** the result holds the page `Dune`

#### Scenario: :rules with nowhere to go
- **WHEN** the map has `:rules` and its `:query` is `[:find (pull ?b [*]) :where [?b :block/marker "TODO"]]`
- **THEN** the SDK returns a parse error saying `:in` names no `%`

### Requirement: Type page property values as Logseq does

The SDK SHALL give each page property a key and a typed value with Logseq's rules: the key is lower case with `_` read as `-`; a value with page references is a set of the names as written; `true` and `false` are booleans; an all-digit value is a number; a value in double quotes is the string inside the quotes; any other value is a string. A page row SHALL expose `:block/name` in lower case, `:block/original-name` and `:block/properties`, the properties of the page's leading properties block. Reading any other attribute SHALL be an unsupported-attribute error naming it.

#### Scenario: Boolean property
- **WHEN** a page has `public:: true` and another has `public:: "true"` and a third has `public:: false`
- **THEN** `(= ?public true)` matches the first page only

#### Scenario: Set property
- **WHEN** a page has `kind:: [[Kind/A]], [[Kind/B]]`
- **THEN** `(contains? ?kinds "Kind/B")` is true and `(contains? ?kinds "kind/b")` is false

#### Scenario: Other attribute
- **WHEN** a view reads `(:db/id row)`
- **THEN** the SDK returns an unsupported-attribute error naming `:db/id`

### Requirement: Evaluate the query over the published pages

The SDK SHALL return the published pages that satisfy every clause, in lower-case page-name order. A binding clause whose function returns nothing, and a predicate that returns false, SHALL drop the row. Withheld pages SHALL contribute no row.

#### Scenario: Missing property drops the row
- **WHEN** a page has no `kind` property and the query binds `(get ?props :kind) ?kinds`
- **THEN** the page is not in the result

#### Scenario: Stable page-name order
- **WHEN** three pages match and carry equal sort keys
- **THEN** they keep lower-case page-name order after a stable `sort-by`

### Requirement: Run result-transform and view functions in a closed language

The SDK SHALL read `:result-transform` and `:view` as functions in a closed subset of ClojureScript: `fn`, `if`, `let`, `and`, `or`, `not`, `when`, strings, keywords, numbers, booleans, `nil`, vectors, maps and sets; `get`, `get-in`, keywords as functions, `contains?`, `count`, `first`, `last`; `sort-by`, `sort`, `compare`, `reverse`, `take`, `drop`; `into`, `vec`, `vector`, `concat`, `map`, `filter`, `remove`, `str`; `=`, `not=`, `<`, `>`, `<=`, `>=`; and `clojure.string/replace`, `join`, `lower-case` and `upper-case`. Any other symbol SHALL be an unsupported-form error naming it. The subset SHALL have no definition, loop, recursion, interop, file access, process access or access to the date, the environment or a random source. `compare` SHALL order `nil` first, strings by UTF-16 code unit and numbers by value, and SHALL throw for a string against a number. `sort-by` SHALL be stable.

#### Scenario: Newest first
- **WHEN** a transform sorts rows by `(get-in row [:block/properties :published])` with the comparator `(fn [a b] (compare b a))` and the values are `2026-02-01T10:00:00Z`, `2026-03-01T10:00:00Z` and `2025-12-31T23:00:00Z`
- **THEN** the rows come back as March, February, December

#### Scenario: Zones sort as strings
- **WHEN** two values are `2026-01-01T00:30:00+02:00` and `2025-12-31T23:00:00Z`
- **THEN** the transform orders them as strings, as Logseq does, not by instant

#### Scenario: Unsupported function
- **WHEN** a view calls `(slurp "x")`
- **THEN** the SDK returns an unsupported-form error naming `slurp`

#### Scenario: Mismatched compare
- **WHEN** a transform compares the string `"a"` with the number `1`
- **THEN** the call throws and the SDK reports a thrown error, not a result

### Requirement: Return a view as a Hiccup tree

The SDK SHALL return a view's result as a tree of elements (tag, attributes, children) and text, holding no HTML. A vector whose first element is a string or a keyword SHALL be an element; nested sequences SHALL flatten; `nil` and `false` SHALL be skipped; numbers SHALL be text. A tag name with `.` or `#` shorthand SHALL be an unsupported-form error.

#### Scenario: Link list
- **WHEN** a view returns `["ul" ["li" ["a" {:href "#/page/x"} "X"]]]`
- **THEN** the tree holds a `ul` with one `li` holding an `a` with `href` `#/page/x` and the text `X`

#### Scenario: Mapped rows flatten
- **WHEN** a view returns `(into ["ul"] (map (fn [r] ["li" (get r :block/original-name)]) rows))` over two rows
- **THEN** the `ul` has two `li` children

### Requirement: Stop a query at its limits

The SDK SHALL stop a query after 20,000,000 evaluation steps, counting each evaluated form and each page-clause pair, and after 64 levels of nested calls, and SHALL report the limit it reached. Two runs over the same garden SHALL give the same result and the same step count.

#### Scenario: Step limit
- **WHEN** a function builds a collection whose processing needs more than 20,000,000 steps
- **THEN** the SDK stops it and reports the step limit

#### Scenario: Repeatable result
- **WHEN** the same query runs twice over the same garden with different `SOURCE_DATE_EPOCH` values
- **THEN** both runs return the same rows in the same order

### Requirement: Keep the evaluator free of garden-specific names

The SDK SHALL hold no page name, property name or entity type that belongs to one garden. The query SHALL decide which pages and keys matter.

#### Scenario: Renamed property and type
- **WHEN** a test copies the gitpa-form query with its property and entity type renamed, over fixture pages renamed the same way
- **THEN** the rows and their order are the same as for the original names

### Requirement: Offer the evaluator to every caller

The SDK SHALL provide one operation that takes the published pages and a parsed advanced query and returns the rows, the view's tree or the failure, with no HTML, so the publisher, the command line and the language server get the same result for the same garden.

#### Scenario: Rows without publishing
- **WHEN** a caller runs the operation on a loaded garden and a query without a `:view`
- **THEN** it receives the rows without publishing any file

### Requirement: Read planning dates, tags and namespaces as Logseq stores them

Logseq 0.10.15's graph parser gives a block `:block/scheduled` and `:block/deadline`, each the date of its `SCHEDULED: <…>` or `DEADLINE: <…>` line as the number `yyyyMMdd`, keeping the last line of each kind ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L254-L270)). It gives a page `:block/tags`, the pages its `tags::` property names, each comma-separated entry or page reference a page of its own, a comma inside `[[…]]` part of the name ([`extract.cljc`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L96-L102)), and `:block/namespace`, the page named by its name up to the last `/`, after slashes at the name's ends are removed; a URL, a name that starts `./` or `../`, and a name that holds `[[` get none ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L287-L318), [`text.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/text.cljs#L79-L85)). It creates the page each of those names when no file has it. In a Markdown graph a block has no `:block/tags`: a block's tags come only from an Org heading, and a block's `tags::` property is a reference.

The SDK SHALL give pages and blocks these attributes the same way, finding a page by its lower-case name. A planning line SHALL count as `lsg`'s list of scheduled and deadline blocks counts it: a line of the block that is not its bullet and starts with `SCHEDULED: <` or `DEADLINE: <` and a `yyyy-MM-dd` date, outside a fenced code block. Over a garden, a page that a `tags::` property or a namespace names SHALL exist for the query even when no file has it, with its namespace parents. The publisher SHALL link only the published pages, and a name no published page has SHALL link nothing.

Logseq parity cases for the pages `:block/tags` and `:block/namespace` name:

- A page with a file, and a page that only links name, SHALL be the tag or namespace parent whose lower-case name matches.
- A page that only tags name SHALL be a page, as Logseq creates it.
- A page that only a property value other than `tags::` names gets no `:block/tags` link, as in Logseq, and is a page when another rule makes it one.
- An alias SHALL be its own page here, as Logseq's database keeps an alias as a page of its own; a tag that names an alias links the alias's page, not its target.
- A namespace parent with no file SHALL be a page, so `(namespace ?p "project")` finds `Project/Plan` when no file is titled `Project`.
- A journal named by a tag SHALL be the journal's page, with or without a file, in any date format Logseq reads as that day, and the journal SHALL stay one page.
- A name written in a different letter case from the page title SHALL find the page, since names compare in lower case.
- A page with `public:: false` SHALL be found over the garden, as Logseq's database holds it, and SHALL be absent on the published site, which runs over published pages only.
- A file under a `:hidden` path in `logseq/config.edn` is read by neither Logseq nor the index, so a tag that names its title gets a page without that file, as Logseq creates one.
- The pages Logseq makes for property keys and in every graph, such as `TODO`, link only when a `tags::` property or a namespace names them.

#### Scenario: Scheduled or due in the next seven days
- **WHEN** today is 2026-12-29, the query is `[:find (pull ?block [*]) :in $ ?start ?next :where (or [?block :block/scheduled ?d] [?block :block/deadline ?d]) [(> ?d ?start)] [(< ?d ?next)]]` with `:inputs [:today :+7d]`, and `pages/Work.md` holds `- TODO Soon` with `SCHEDULED: <2026-12-30 Wed>`, `- TODO Due` with `DEADLINE: <2027-01-02 Sat>`, `- TODO Later` with `SCHEDULED: <2027-02-01 Mon>` and `- TODO Undated`
- **THEN** the result is `TODO Soon` and `TODO Due`

#### Scenario: The last planning line of a kind
- **WHEN** a block holds `SCHEDULED: <2026-12-20 Sun>` and then `SCHEDULED: <2026-12-30 Wed>`
- **THEN** its `:block/scheduled` is `20261230`

#### Scenario: A pulled block keeps its dates
- **WHEN** a query pulls a block with `SCHEDULED: <2026-12-30 Wed>` and a `:result-transform` reads `(get b :block/scheduled)`
- **THEN** the transform reads `20261230`

#### Scenario: Pages with a tag
- **WHEN** the query is `[:find (pull ?p [*]) :in $ ?tag :where [?t :block/name ?tag] [?p :block/tags ?t]]` with `:inputs ["book"]`, `pages/Dune.md` starts with `tags:: [[Book]], sci-fi` and no file is titled `Book`
- **THEN** the result is the page `Dune`

#### Scenario: Every page used as a tag
- **WHEN** the query calls `(all-page-tags ?p)`, `pages/Dune.md` starts with `tags:: [[Book]], sci-fi` and `pages/Rust.md` starts with `tags:: language`
- **THEN** the result holds `Book`, `language` and `sci-fi`

#### Scenario: A block's tags property is no tag
- **WHEN** the query calls `(all-page-tags ?p)` and the only `tags::` in the garden is on a block below a page's first line
- **THEN** the result is empty

#### Scenario: A journal tag in two spellings
- **WHEN** `journals/2026_12_29.md` exists, the title format is `MMM do, yyyy`, and `pages/Trip.md` starts with `tags:: [[Dec 29th, 2026]], [[2026-12-29]]`
- **THEN** `[?t :block/journal? true] [?p :block/tags ?t]` finds `Trip`, `[?p :block/journal? true]` finds the journal once, and no page is named `[[Dec 29th` or `2026]]`

#### Scenario: A URL tag has no namespace
- **WHEN** a page starts with `tags:: https://x.org/a`
- **THEN** the page `https://x.org/a` has no `:block/namespace`, and no page `https:` is created

#### Scenario: The children of a namespace
- **WHEN** the query is `[:find (pull ?p [*]) :where (namespace ?p "omarchy/hypothesis") (page-property ?p :status "open")]`, the advanced form of a query in codekiln's garden, and the garden holds the pages `Omarchy/Hypothesis/Memory` with `status:: open` and `Omarchy/Hypothesis/Theme` with `status:: refuted`, and no file titled `Omarchy/Hypothesis`
- **THEN** the result is the page `Omarchy/Hypothesis/Memory`

#### Scenario: A page's namespace parent
- **WHEN** the query is `[:find (pull ?parent [*]) :where [?p :block/name "omarchy/hypothesis/theme"] [?p :block/namespace ?parent]]`
- **THEN** the result is the page `Omarchy/Hypothesis`, which has no file

### Requirement: Return values and aggregates as Logseq's :find does

Logseq 0.10.15 runs the query with Datascript, which answers a `:find` of variables and aggregates with a set of tuples: it keeps each distinct tuple of the `:find` variables once, groups the tuples by the plain variables, and gives each group one tuple with each aggregate computed over the group ([Datascript 1.5.3's `query.cljc`](https://github.com/tonsky/datascript/blob/1.5.3/src/datascript/query.cljc)). Logseq flattens the tuples into one list, runs the `:result-transform` on it, and, when the first result is neither a block nor a page, shows each result as a list item, written by ClojureScript's `str` ([`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L33-L56), [`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L102-L111)). A query that matches nothing gives no tuple, so an aggregate over no match shows `No matched result`.

The SDK SHALL answer a `:find` of variables and aggregates the same way:

- Each distinct tuple of the `:find` variables SHALL count once.
- Without an aggregate, each tuple SHALL be one result. With one, the tuples SHALL group by the plain variables, and each group SHALL give one tuple.
- `count` SHALL count the group's tuples, `count-distinct` the distinct values, `sum` and `avg` SHALL add the numbers and divide by their count, and `min` and `max` SHALL take the least and greatest value by ClojureScript's `compare`. `avg`, `min` and `max` over a value they can't compare SHALL throw, and the query SHALL fail with the error. `sum` over text SHALL throw too, which differs from Logseq: ClojureScript's `+` joins the text into one string, and a sum of text has no use a person would want.
- A variable that names a page or a block SHALL give its `:db/id`.
- The tuples SHALL come in `compare` order of their values, since Datascript's set has no order of its own, and SHALL then flatten into one list for the `:result-transform`.
- Each result SHALL be shown as its text: a string as written, a number as JavaScript writes it, and any other value as `pr-str` writes it.

In the editor, the query view SHALL list each value on its own line with no place to open and `N results` in its title, `gr` SHALL show the values in a message, and `\jn` SHALL list them as items without a location, as the language server's requirements say. The publisher SHALL give the values to the `:result-transform` and the `:view`, and SHALL fail a query without a `:view`, which has no table to show values in.

The values are text, not pages, so the page cases of the Logseq parity rule apply only through the attributes the query reads, which the other requirements cover.

#### Scenario: Page names
- **WHEN** the query is `[:find ?name :in $ ?tag :where [?t :block/name ?tag] [?p :block/tags ?t] [?p :block/name ?name]]` with `:inputs ["programming"]`, Logseq's guide example 6, and `pages/Rust.md` and `pages/Python.md` start with `tags:: programming`
- **THEN** the result is the values `python` and `rust`

#### Scenario: Count the blocks of the current page
- **WHEN** the query is `[:find (count ?b) :in $ ?current-page :where [?p :block/name ?current-page] [?b :block/page ?p]]` with `:inputs [:current-page]`, Logseq's guide example 19, and the query's page holds the query block and two other blocks
- **THEN** the result is the value `3`

#### Scenario: A count for each page
- **WHEN** the query is `[:find ?name (count ?b) :where [?b :block/marker "TODO"] [?b :block/page ?p] [?p :block/name ?name]]`, `pages/Work.md` holds two TODO blocks and `pages/Home.md` holds one
- **THEN** the result is the values `home`, `1`, `work` and `2`

#### Scenario: A count over nothing
- **WHEN** the query is `[:find (count ?b) :where [?b :block/marker "WAITING"]]` and no block is WAITING
- **THEN** the result is empty, and the query view shows `No matched result`

#### Scenario: The latest journal day
- **WHEN** the query is `[:find (max ?d) :where [?p :block/journal-day ?d]]` and the garden holds the journals of 2026-12-28 and 2026-12-29
- **THEN** the result is the value `20261229`

#### Scenario: A view over values on the published site
- **WHEN** a published page holds the query of Logseq's guide example 5, `[:find ?tag-name :where [?tag :block/name ?tag-name]]`, with a `:view` that maps each value to a link
- **THEN** the view gets the published pages' lower-case names, and the same query without a `:view` fails

### Requirement: Read a block's parent as Logseq stores it

Logseq 0.10.15's graph parser gives each block `:block/parent`: the block it is indented under, or its page when it is at the top of the page ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L700-L766)). `pull [*]` gives it as a map of its `:db/id`. The input `:current-block` resolves to the `:db/id` of the query's own block and `:parent-block` to that block's parent, and with no block each stays the keyword ([`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L98-L104), [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L149-L160)).

The SDK SHALL give each block `:block/parent` the same way: the block it is a child of in its page's outline, or its page. A pulled block SHALL hold `:block/parent` as a map of its `:db/id`. A pattern whose value variable `:block/parent` binds SHALL find pages and blocks alike, even when an earlier `:block/properties` clause reads that variable first. The query's own block SHALL be the block whose text holds the `#+BEGIN_QUERY` line, so `:current-block` names it and `:parent-block` names its parent; a journal default query has no block.

`:block/parent` names a page only for a top-level block, and that page always has a file, so the other page cases of the Logseq parity rule do not apply.

#### Scenario: The children of the query's block
- **WHEN** the map is Logseq's guide example 18, with `:inputs [:current-block]` and the query `[:find (pull ?b [*]) :in $ ?current-block :where [?b :block/parent ?current-block]]`, and the query block holds the children `- Child one` and `- Child two`, the second with its own child `- Grandchild`
- **THEN** the result is `Child one` and `Child two`

#### Scenario: The siblings of the query's block
- **WHEN** the map's `:inputs` is `[:parent-block]`, the query is `[:find (pull ?b [*]) :in $ ?parent :where [?b :block/parent ?parent]]`, and the query block and `- Sibling` are children of `- Parent`
- **THEN** the result is `Sibling`, since the query's own block is left out

#### Scenario: A top-level block's parent is its page
- **WHEN** the query is `[:find (pull ?b [*]) :where [?b :block/parent ?p] [?p :block/name "work"]]` and `pages/Work.md` holds `- Top` with the child `- Nested`
- **THEN** the result is `Top`

#### Scenario: A parent found by its properties
- **WHEN** the query is `[:find (pull ?b [*]) :where [?p :block/properties ?pr] [(get ?pr :type) ?t] [(= ?t "project")] [?b :block/parent ?p]]`, and `pages/Plan.md` has `type:: project` and holds `- Goals` with `type:: project` and its child `- Ship it`
- **THEN** the result is `Goals` and `Ship it`

#### Scenario: A default query names the current block
- **WHEN** a journal default query has `:inputs [:current-block]` and the query `[:find (pull ?b [*]) :in $ ?c :where [?b :block/parent ?c]]`
- **THEN** the input stays the keyword `:current-block`, and the query matches nothing

#### Scenario: A pulled block's parent
- **WHEN** a query pulls a nested block and a `:result-transform` reads `(get-in b [:block/parent :db/id])`
- **THEN** the transform reads the `:db/id` of the block's parent

### Requirement: Read a block's creation and update times as Logseq stores them

In a file graph, Logseq 0.10.15 gives a block `:block/created-at` and `:block/updated-at` from its `created-at::` and `updated-at::` properties when the value is a whole number ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L601-L607)). It reads a value of digits alone as a number ([`text.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/text.cljs#L87-L98)) and a key in lower case with `_` and spaces turned into `-` ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L210-L216)). Logseq writes these properties when `:feature/enable-block-timestamps?` is on.

The SDK SHALL give a block `:block/created-at` and `:block/updated-at` the same way: the number of milliseconds its `created-at::` or `updated-at::` property holds, read from the typed properties that `:block/properties` gives, and absent when the block has no such property or its value holds anything but digits. A page SHALL have neither attribute, because Logseq fills a page's times from when it first indexed the page, which no file records. A `:result-transform` SHALL be able to read every key a pulled block holds, these times, `:block/parent`, `:block/scheduled` and `:block/deadline` among them.

The page cases of the Logseq parity rule do not apply: these attributes hold numbers, not pages.

#### Scenario: Blocks made in the last week
- **WHEN** the query is `[:find (pull ?b [*]) :in $ ?start :where [?b :block/created-at ?t] [(>= ?t ?start)]]` with `:inputs [:-7d-ms]`, and `pages/Work.md` holds `- New` with `created-at::` a time three days ago, `- Old` with `created-at::` a time thirty days ago, and `- Plain` with no property
- **THEN** the result is the block `New`

#### Scenario: A transform sorts by creation time
- **WHEN** the map's `:result-transform` is `(fn [result] (sort-by (fn [h] (get h :block/created-at)) result))`, as Logseq's guide does for slipping and stalled tasks, and the blocks are `TODO b` with `created-at:: 1609244764756` and then `TODO a` with `created-at:: 1609244703085`
- **THEN** the result is `TODO a` and then `TODO b`

#### Scenario: A key written with an underscore
- **WHEN** a block holds `Updated_At:: 1609246099894` and the query reads `[?b :block/updated-at ?u]`
- **THEN** `?u` is `1609246099894`

#### Scenario: A value that is no whole number
- **WHEN** a block holds `created-at:: 2026-12-29`
- **THEN** a pulled copy of the block has no `:block/created-at`, and `[?b :block/created-at]` does not find it

#### Scenario: A page variable
- **WHEN** the query reads `[?p :block/name "work"]` and `[?p :block/created-at ?t]`
- **THEN** the result is empty

### Requirement: Resolve the millisecond inputs to local times

Logseq 0.10.15 resolves these inputs to milliseconds since the Unix epoch ([`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L53-L144)):

- `:right-now-ms` is the current time;
- `:start-of-today-ms` and `:today-start` are today at 00:00:00.000, and `:end-of-today-ms` and `:today-end` today at 23:59:59.999;
- `:today-HH`, `:today-HHMM`, `:today-HHMMSS` and `:today-HHMMSSmmm` are today at that time, the digits padded with zeros and the hour capped at 23, the minute and second at 59 and the millisecond at 999;
- `:+N<unit>-<time>` and `:-N<unit>-<time>`, where the unit is `d`, `w`, `m` or `y` and the time is `start`, `end`, `ms` or digits as above, are the date that far from today, as `:+N<unit>` gives it, at that time; `ms` is 00:00:00.000 after `-` and 23:59:59.999 after `+`;
- `:Nd-before-ms` is `:-Nd-ms` and `:Nd-after-ms` is `:+Nd-ms`.

Each time is local: Logseq sets it with JavaScript's `Date.setHours`, which uses the time zone's offset on that date.

The SDK SHALL resolve each of these inputs the same way, with the current time and the local time zone from the clock its caller gives. `lsg lsp` SHALL give the operating system's clock and time zone. A caller that gives no clock SHALL get the system time with local time read as UTC. An input of these shapes that Logseq's dispatch accepts but can't resolve, such as `:+7d-` or `:today-ms`, SHALL behave as Logseq does: `:+7d-` an unsupported-form error naming it, and `:today-ms` the keyword itself.

The page cases of the Logseq parity rule do not apply: these inputs are numbers, not pages.

#### Scenario: Times of today
- **WHEN** the clock reads local time as UTC, today is 2026-12-29, and the inputs are `[:today-start :today-end :end-of-today-ms :today-1230 :today-99]`
- **THEN** they resolve to the milliseconds of 2026-12-29 at 00:00:00.000, 23:59:59.999, 23:59:59.999, 12:30:00.000 and 23:00:00.000 UTC

#### Scenario: A week ago and a week ahead
- **WHEN** the clock reads local time as UTC, today is 2026-12-29, and the inputs are `[:-1w-ms :+1w-ms :-1m-start :+1d-1200 :7d-before-ms]`
- **THEN** they resolve to the milliseconds of 2026-12-22 at 00:00:00.000, 2027-01-05 at 23:59:59.999, 2026-11-29 at 00:00:00.000, 2026-12-30 at 12:00:00.000 and 2026-12-22 at 00:00:00.000 UTC

#### Scenario: The current time
- **WHEN** the clock's current time is `1798545600000` and the inputs are `[:right-now-ms]`
- **THEN** the input resolves to `1798545600000`

#### Scenario: A time zone with daylight saving
- **WHEN** `lsg lsp` runs in the time zone `America/New_York`, today is 2026-11-03, and the input is `:-3d-start`
- **THEN** the input resolves to 2026-10-31 at 00:00 in New York, which is 04:00 UTC, while `:today-start` resolves to 05:00 UTC

### Requirement: Name a page without a file as Logseq keeps it

An advanced query SHALL read `:block/original-name` of a page no file holds, whether links name it or it is a namespace parent of a title, in the spelling the `garden-index` requirements "Offer pages that only references create" and "Spell a title's namespace parent as Logseq keeps it" give it, not in lower case.

#### Scenario: A namespace parent's original name

- **WHEN** `journals/2026_01_02.md` writes `[[Rulesync/Skill/B]]`, `pages/rulesync___Skill___A.md` exists, and a query runs `[:find ?n :where [?p :block/name "rulesync"] [?p :block/original-name ?n]]`
- **THEN** the query answers `Rulesync`
