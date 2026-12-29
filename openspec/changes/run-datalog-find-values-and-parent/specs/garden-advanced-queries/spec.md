## MODIFIED Requirements

### Requirement: Read a Datalog subset over pages

The SDK SHALL read a `:query` of the form `[:find … :in $ ?a … % :where …]`, where `:in` is optional and names the `$` source, then one variable for each of the map's `:inputs`, and `%` at most once for a value that holds rules. `:find` SHALL be `(pull ?x [*])` alone, or one or more of a variable `?x` and an aggregate `(count ?x)`, `(count-distinct ?x)`, `(sum ?x)`, `(avg ?x)`, `(min ?x)` or `(max ?x)`, as the requirement on values and aggregates says. Its clauses SHALL be data patterns `[?e :attribute]` or `[?e :attribute v]`, where `?e` is a variable or the wildcard `_`, and `v` is a variable, a literal or `_`; binding clauses `[(get ?m :key) ?out]` and `[(str a) ?out]`; predicate clauses `[(contains? a b)]`, `[(= a b)]`, `[(not= a b)]`, `[(< a b)]`, `[(> a b)]`, `[(<= a b)]`, `[(>= a b)]`, `[(get ?m :key)]`, `[(missing? $ ?e :attribute)]`, `[(clojure.string/includes? a b)]`, `[(clojure.string/starts-with? a b)]` and `[(clojure.string/ends-with? a b)]` over bound variables and literals, a literal set such as `#{"NOW" "DOING"}` included; the combining clauses `(and …)`, `(or …)`, `(or-join [?a …] …)`, `(not …)` and `(not-join [?a …] …)`; and rule calls `(name a …)`. The attributes SHALL be the page attributes `:block/name`, `:block/original-name`, `:block/journal?`, `:block/journal-day`, `:block/tags` and `:block/namespace`; the block attributes `:block/marker`, `:block/priority`, `:block/content`, `:block/page`, `:block/parent`, `:block/refs`, `:block/path-refs`, `:block/scheduled` and `:block/deadline`; and `:block/properties`, which belongs to a page unless the same variable has a block attribute or a `missing?` test on `:block/name` or `:block/original-name` outside a `not`. A clause that reads an unbound variable, a `:find` variable no clause binds, a `not` none of whose variables is bound before it, and a `not-join` whose join variables are not all bound before it SHALL be parse errors. Any other attribute, clause, `:find` shape, `:with`, a call to a rule the query has not been given, or a rule that calls itself, directly or through another rule, SHALL be an unsupported-form error naming the form and its byte offset.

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
- **WHEN** the SDK reads a query with the clause `[?b :block/created-at ?t]`
- **THEN** it returns an unsupported-form error naming `:block/created-at`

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
- `:block/marker` SHALL be a block's task marker in upper case and `:block/priority` its priority letter, each absent when the block has none. `:block/content` SHALL be the block's own text after its bullet. `:block/page` SHALL be the block's page, and `:block/parent` its parent, as the requirement on a block's parent says. `:block/refs` SHALL be the pages the block names and `:block/path-refs` those of the block and its ancestors, with its page, as the simple query evaluator reads them. `:block/properties` SHALL be the block's properties, typed as a page's are, and absent when it has none.
- Each input SHALL resolve as Logseq resolves it: `:today`, `:yesterday` and `:tomorrow` to a `yyyyMMdd` number; `:+Nd`, `:-Nd`, `:+Nw`, `:-Nm`, `:+Ny` and the like, and the older `:Nd`, `:Nd-before` and `:Nd-after`, to the date that far from today, months clamped to the month's last day; `:query-page` to the lower-case name of the query's page; `:current-page` to the lower-case name of the query's page, or of today's journal for a query with no page; `:current-block` to the query's own block and `:parent-block` to that block's parent, each as its `:db/id`, and each the keyword itself for a query with no block. A string that is a page reference, such as `"[[Work]]"`, SHALL resolve to the page's lower-case name, `"work"`. Any other string, number or boolean SHALL pass through, and a keyword Logseq does not resolve SHALL stay a keyword. An input Logseq resolves to a time in milliseconds SHALL be an unsupported-form error naming it. The value that `%` names, from `:inputs` or `:rules`, SHALL hold rules and SHALL not resolve as an input.
- Before the transform, blocks SHALL come in path order and then source order, and pages in lower-case page-name order. Each block SHALL reach the transform as a map of `:db/id`, `:block/content`, `:block/page`, `:block/parent` and, when present, `:block/marker`, `:block/priority`, `:block/scheduled`, `:block/deadline` and `:block/properties`.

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

#### Scenario: An input lsg can't resolve
- **WHEN** the map's `:inputs` is `[:right-now-ms]`
- **THEN** the query fails with an unsupported-form error naming `:right-now-ms`

#### Scenario: The publisher meets a query over blocks
- **WHEN** a published page holds a query that reads `:block/marker`
- **THEN** the publisher's `Query failed:` line names `:block/marker`

## ADDED Requirements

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
