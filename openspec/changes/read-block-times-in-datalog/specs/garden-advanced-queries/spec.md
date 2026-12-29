## MODIFIED Requirements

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

## ADDED Requirements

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
