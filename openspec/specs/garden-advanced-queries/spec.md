## Purpose

Define how the SDK reads and runs an advanced query's Datalog `:query`, `:result-transform` and `:view` over the published pages while the site builds, so the publisher can write the result into the page with no script in the browser.

## Requirements

### Requirement: Read a Datalog subset over pages

The SDK SHALL read a `:query` of the form `[:find (pull ?x [*]) :in $ ?a … :where …]`, where `:in` is optional and names the `$` source and then one variable for each of the map's `:inputs`. Its clauses SHALL be data patterns `[?e :attribute]` or `[?e :attribute v]`, where `v` is a variable, a literal or the wildcard `_`; binding clauses `[(get ?m :key) ?out]`; and predicate clauses `[(contains? a b)]`, `[(= a b)]`, `[(not= a b)]`, `[(< a b)]`, `[(> a b)]`, `[(<= a b)]` and `[(>= a b)]` over bound variables and literals, a literal set such as `#{"NOW" "DOING"}` included. The attributes SHALL be the page attributes `:block/name`, `:block/original-name`, `:block/journal?` and `:block/journal-day`; the block attributes `:block/marker`, `:block/priority`, `:block/content`, `:block/page`, `:block/refs` and `:block/path-refs`; and `:block/properties`, which belongs to a page unless the same variable has a block attribute. A clause that reads an unbound variable SHALL be a parse error. Any other attribute, clause, `:find` shape, `:with`, `or`, `not` or rule SHALL be an unsupported-form error naming the form and its byte offset.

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

#### Scenario: A form outside the subset
- **WHEN** the SDK reads a query with the clause `(not [?b :block/marker "DONE"])`
- **THEN** it returns an unsupported-form error naming `not`

### Requirement: Run a Datalog query over blocks

Logseq 0.10.15 runs an advanced query's `:query` over its database, resolves each of the map's `:inputs` first ([`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L19-L30), [`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L75-L160)), removes the query's own block, gives each block its page as `:db/id`, `:block/name`, `:block/original-name` and `:block/journal-day`, runs the `:result-transform`, and then, unless the map sets `:remove-block-children? false`, leaves out a block whose parent is in the result ([`result.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query/result.cljs#L57-L80), [`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs)). It lists the blocks under the query ([`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L146-L163)).

The SDK SHALL run a Datalog query in the subset over the pages and blocks of the selected visible documents the same way, with these values:

- `:block/journal?` SHALL be `true` for a journal page and `false` for any other page; `:block/journal-day` SHALL be a journal's date as the number `yyyyMMdd`.
- `:block/marker` SHALL be a block's task marker in upper case and `:block/priority` its priority letter, each absent when the block has none. `:block/content` SHALL be the block's own text after its bullet. `:block/page` SHALL be the block's page. `:block/refs` SHALL be the pages the block names and `:block/path-refs` those of the block and its ancestors, with its page, as the simple query evaluator reads them. `:block/properties` SHALL be the block's properties, typed as a page's are, and absent when it has none.
- Each input SHALL resolve as Logseq resolves it: `:today`, `:yesterday` and `:tomorrow` to a `yyyyMMdd` number; `:+Nd`, `:-Nd`, `:+Nw`, `:-Nm`, `:+Ny` and the like, and the older `:Nd`, `:Nd-before` and `:Nd-after`, to the date that far from today, months clamped to the month's last day; `:query-page` to the lower-case name of the query's page; `:current-page` to the lower-case name of the query's page, or of today's journal for a query with no page. A string that is a page reference, such as `"[[Work]]"`, SHALL resolve to the page's lower-case name, `"work"`. Any other string, number or boolean SHALL pass through, and a keyword Logseq does not resolve SHALL stay a keyword. An input Logseq resolves to a time in milliseconds, `:current-block` or `:parent-block` SHALL be an unsupported-form error naming it. `:rules` SHALL be an unsupported-form error.
- Before the transform, blocks SHALL come in path order and then source order, and pages in lower-case page-name order. Each block SHALL reach the transform as a map of `:db/id`, `:block/content`, `:block/page` and, when present, `:block/marker`, `:block/priority` and `:block/properties`.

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
