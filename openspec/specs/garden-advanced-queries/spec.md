## Purpose

Define how the SDK reads and runs an advanced query's Datalog `:query`, `:result-transform` and `:view` over the published pages while the site builds, so the publisher can write the result into the page with no script in the browser.

## Requirements

### Requirement: Read a Datalog subset over pages

The SDK SHALL read a `:query` of the form `[:find (pull ?x [*]) :in $ ?a … % :where …]`, where `:in` is optional and names the `$` source, then one variable for each of the map's `:inputs`, and `%` at most once for a value that holds rules. Its clauses SHALL be data patterns `[?e :attribute]` or `[?e :attribute v]`, where `?e` is a variable or the wildcard `_`, and `v` is a variable, a literal or `_`; binding clauses `[(get ?m :key) ?out]` and `[(str a) ?out]`; predicate clauses `[(contains? a b)]`, `[(= a b)]`, `[(not= a b)]`, `[(< a b)]`, `[(> a b)]`, `[(<= a b)]`, `[(>= a b)]`, `[(get ?m :key)]`, `[(missing? $ ?e :attribute)]`, `[(clojure.string/includes? a b)]`, `[(clojure.string/starts-with? a b)]` and `[(clojure.string/ends-with? a b)]` over bound variables and literals, a literal set such as `#{"NOW" "DOING"}` included; the combining clauses `(and …)`, `(or …)`, `(or-join [?a …] …)`, `(not …)` and `(not-join [?a …] …)`; and rule calls `(name a …)`. The attributes SHALL be the page attributes `:block/name`, `:block/original-name`, `:block/journal?`, `:block/journal-day`, `:block/tags` and `:block/namespace`; the block attributes `:block/marker`, `:block/priority`, `:block/content`, `:block/page`, `:block/refs`, `:block/path-refs`, `:block/scheduled` and `:block/deadline`; and `:block/properties`, which belongs to a page unless the same variable has a block attribute or a `missing?` test on `:block/name` or `:block/original-name` outside a `not`. A clause that reads an unbound variable, a `not` none of whose variables is bound before it, and a `not-join` whose join variables are not all bound before it SHALL be parse errors. Any other attribute, clause, `:find` shape, `:with`, a call to a rule the query has not been given, or a rule that calls itself, directly or through another rule, SHALL be an unsupported-form error naming the form and its byte offset.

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

#### Scenario: A form outside the subset
- **WHEN** the SDK reads a query with the clause `[?b :block/parent ?parent]`
- **THEN** it returns an unsupported-form error naming `:block/parent`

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

Logseq 0.10.15 runs an advanced query's `:query` over its database, resolves each of the map's `:inputs` first ([`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L19-L30), [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L75-L160)), removes the query's own block, gives each block its page as `:db/id`, `:block/name`, `:block/original-name` and `:block/journal-day`, runs the `:result-transform`, and then, unless the map sets `:remove-block-children? false`, leaves out a block whose parent is in the result ([`result.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query/result.cljs#L57-L80), [`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs)). It lists the blocks under the query ([`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L146-L163)).

The SDK SHALL run a Datalog query in the subset over the pages and blocks of the selected visible documents the same way, with these values:

- `:block/journal?` SHALL be `true` for a journal page and `false` for any other page; `:block/journal-day` SHALL be a journal's date as the number `yyyyMMdd`.
- `:block/scheduled` and `:block/deadline` SHALL be the date of the block's last `SCHEDULED: <…>` or `DEADLINE: <…>` line as the number `yyyyMMdd`, each absent when the block has none, as the requirement on planning dates, tags and namespaces says.
- `:block/marker` SHALL be a block's task marker in upper case and `:block/priority` its priority letter, each absent when the block has none. `:block/content` SHALL be the block's own text after its bullet. `:block/page` SHALL be the block's page. `:block/refs` SHALL be the pages the block names and `:block/path-refs` those of the block and its ancestors, with its page, as the simple query evaluator reads them. `:block/properties` SHALL be the block's properties, typed as a page's are, and absent when it has none.
- Each input SHALL resolve as Logseq resolves it: `:today`, `:yesterday` and `:tomorrow` to a `yyyyMMdd` number; `:+Nd`, `:-Nd`, `:+Nw`, `:-Nm`, `:+Ny` and the like, and the older `:Nd`, `:Nd-before` and `:Nd-after`, to the date that far from today, months clamped to the month's last day; `:query-page` to the lower-case name of the query's page; `:current-page` to the lower-case name of the query's page, or of today's journal for a query with no page. A string that is a page reference, such as `"[[Work]]"`, SHALL resolve to the page's lower-case name, `"work"`. Any other string, number or boolean SHALL pass through, and a keyword Logseq does not resolve SHALL stay a keyword. An input Logseq resolves to a time in milliseconds, `:current-block` or `:parent-block` SHALL be an unsupported-form error naming it. The value that `%` names, from `:inputs` or `:rules`, SHALL hold rules and SHALL not resolve as an input.
- Before the transform, blocks SHALL come in path order and then source order, and pages in lower-case page-name order. Each block SHALL reach the transform as a map of `:db/id`, `:block/content`, `:block/page` and, when present, `:block/marker`, `:block/priority`, `:block/scheduled`, `:block/deadline` and `:block/properties`.

The SDK SHALL answer with the blocks or pages left after these steps, in the transform's order, and SHALL drop a transform result that is no block of the garden. The publisher SHALL keep running Datalog only over pages: a query over blocks SHALL fail with a message that names the first block attribute it reads.

The page cases of the Logseq parity rule apply only to `:block/page`, `:block/refs` and `:block/path-refs`. `:block/page` is always a page with a file, since only a file holds blocks. `:block/refs` and `:block/path-refs` name pages as the simple query evaluator resolves them, whose requirements cover the page cases. A journal without a file has no blocks, so no block query finds it.

#### Scenario: Tasks in progress
- **WHEN** the query is `[:find (pull ?b [*]) :where [?b :block/marker "DOING"]]` and `pages/Work.md` holds `- DOING Review` and `- TODO Later`
- **THEN** the result is the block `DOING Review`

#### Scenario: Relative-date inputs
- **WHEN** today is 2026-12-28, the query is Logseq's NOW template with `:inputs [:14d :today]`, and `journals/2026_12_14.md` holds `- NOW Old enough` and `journals/2026_12_13.md` holds `- NOW Too old`
- **THEN** the result holds `NOW Old enough` and leaves out `NOW Too old`

#### Scenario: A transform sorts the blocks
- **WHEN** the map's `:result-transform` is `(fn [result] (sort-by (fn [h] (get h :block/priority "Z")) result))` and the blocks are `NOW [#B] b` and then `NOW [#A] a`
- **THEN** the result is `NOW [#A] a` and then `NOW [#B] b`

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

#### Scenario: An input lsg can't resolve
- **WHEN** the map's `:inputs` is `[:right-now-ms]`
- **THEN** the query fails with an unsupported-form error naming `:right-now-ms`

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
