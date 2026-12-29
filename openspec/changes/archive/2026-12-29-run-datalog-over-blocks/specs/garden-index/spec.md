## MODIFIED Requirements

### Requirement: Evaluate the query block at an offset

The index SHALL find the `#+BEGIN_QUERY` block that holds an offset, from the start of the line that holds `#+BEGIN_QUERY` to the end of `#+END_QUERY`, in any letter case, where the line holds only a bullet or indentation before `#+BEGIN_QUERY`. It SHALL read the map between the two lines. A simple `:query` SHALL be evaluated as a `{{query …}}` is, keeping blocks whose parent block matches when the map sets `:remove-block-children? false`. A Datalog `:query` SHALL run over every page with a file and every page a block names that has no file, and over the blocks of each page with a file, as `garden-advanced-queries` defines, with its `:inputs` and `:result-transform` and without its `:view`, with the query's block as its own block and the query's page as `:query-page`. A query over pages SHALL answer with the start of each page's file, and a query over blocks with each block's first line, from its bullet to the line's end.

#### Scenario: A simple query in a map

- **WHEN** the index evaluates `{:query [[Fruit/Pear]]}` in a query block of the fixture garden
- **THEN** the answer is the same as for `{{query [[Fruit/Pear]]}}`

#### Scenario: Children kept

- **WHEN** the map also sets `:remove-block-children? false`
- **THEN** the answer also holds `also called [[Pyrus]]` in `pages/Fruit.md`

#### Scenario: A Datalog query over pages

- **WHEN** the map's `:query` matches pages whose `type` property holds `Category`, and the map has a `:view`
- **THEN** the answer is the start of `pages/Fruit.md` and of `pages/Recipes.md`

#### Scenario: A Datalog query over blocks

- **WHEN** the map's `:query` is `[:find (pull ?b [*]) :where [?b :block/marker "TODO"]]` and `pages/Work.md` holds `- TODO Write`
- **THEN** the answer holds the first line of `- TODO Write` in `pages/Work.md`

#### Scenario: A block without its end line

- **WHEN** the document has `#+BEGIN_QUERY` and no `#+END_QUERY`
- **THEN** the index finds no query block

### Requirement: List the NOW and NEXT tasks of a day

Logseq 0.10.15 shows, below today's journal, each map under `:default-queries {:journals [...]}` in the graph's `logseq/config.edn`, in order, and adds no queries of its own when the key is missing ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L211-L226), [`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L335-L345)). It leaves out a query whose result is empty ([`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L188)). The `logseq/config.edn` Logseq writes into a new graph holds two, NOW and NEXT ([`config.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L206-L241)).

The index SHALL answer, for a day, with each journal default query of the garden in config order, each with its title and its outcome: the blocks or pages it matches, or the reason `lsg` can't run it. A garden with no `logseq/config.edn` SHALL get the two queries of Logseq's template; a config with no `:default-queries`, or none under `:journals`, SHALL get none. The title SHALL be the `:title` string, or the text of a `:title` element, as written, emoji included.

A query SHALL run this way, with the day as today:

- A simple query, a `:query` string or list, SHALL run with the evaluator `{{query}}` uses, leaving out a block whose parent matches unless the map sets `:remove-block-children? false`.
- A Datalog `:query` in the subset SHALL run as a `#+BEGIN_QUERY` block's does, over pages or blocks, with no own block and no query page. Logseq's NOW and NEXT run this way.
- Any other query SHALL give the reason it can't run: the query form `lsg` doesn't support yet, or the read error.

Each listed block SHALL appear once, with its file, the place of its bullet's `-` and its first line's text after the bullet.

The queries are about blocks and the pages a query matches, not about which page a name names, so the page cases of the Logseq parity rule apply only through the evaluators, whose own requirements cover them.

#### Scenario: Tasks in progress over the last two weeks

- **WHEN** the garden has no `logseq/config.edn`, the day is 2026-12-28 and `journals/2026_12_28.md` holds `- NOW Draft`, `journals/2026_12_14.md` holds `- DOING [#B] Review`, `journals/2026_12_13.md` holds `- NOW Old`, and `pages/Work.md` holds `- NOW Elsewhere`
- **THEN** the query titled `🔨 NOW` holds `DOING [#B] Review` and then `NOW Draft`, and leaves out `NOW Old` and `NOW Elsewhere`

#### Scenario: Tasks to do in the coming week

- **WHEN** the garden's config holds Logseq's template queries, the day is 2026-12-28 and `journals/2026_12_29.md` holds `- TODO Buy milk` and `- DONE Paid`, `journals/2027_01_03.md` holds `- LATER Call`, `journals/2027_01_04.md` holds `- TODO Too far`, and `journals/2026_12_28.md` holds `- TODO Today`
- **THEN** the query titled `📅 NEXT` holds `TODO Buy milk` and `LATER Call` only

#### Scenario: A task inside another task

- **WHEN** the day is 2026-12-28 and `journals/2026_12_28.md` holds `- NOW Parent` with the child `- NOW Child`, and `- Notes` with the child `- NOW Under notes`
- **THEN** NOW holds `NOW Parent` and `NOW Under notes`, and leaves out `NOW Child`

#### Scenario: A heading task and a word that is not a marker

- **WHEN** the day is 2026-12-28 and `journals/2026_12_28.md` holds `- ## NOW Plan` and `- NOWHERE to go`
- **THEN** NOW holds `## NOW Plan` and leaves out `NOWHERE to go`

#### Scenario: A graph's own simple query

- **WHEN** the config's `:default-queries` holds `{:journals [{:title "Waiting" :query (task WAITING)}]}` and `pages/Work.md` holds `- WAITING Reply`
- **THEN** the index answers with one query titled `Waiting` that holds `WAITING Reply`, and with no NOW or NEXT

#### Scenario: A Datalog query over blocks that is not the template's

- **WHEN** the config's `:default-queries` holds a map titled `Doing` whose `:query` is `[:find (pull ?b [*]) :where [?b :block/marker "DOING"]]` and `pages/Work.md` holds `- DOING Review`
- **THEN** the index answers with a query titled `Doing` that holds `DOING Review`

#### Scenario: A query lsg can't run yet

- **WHEN** the config's `:default-queries` holds a map titled `Open` whose `:query` uses `(or …)`
- **THEN** the index answers with a query titled `Open` whose outcome is a reason that names `or`

#### Scenario: A config without default queries

- **WHEN** `logseq/config.edn` holds `{:journal/page-title-format "yyyy-MM-dd"}` and today's journal holds `- NOW Draft`
- **THEN** the index answers with no queries
