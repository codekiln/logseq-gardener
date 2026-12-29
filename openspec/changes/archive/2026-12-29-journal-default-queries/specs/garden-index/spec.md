## MODIFIED Requirements

### Requirement: List the NOW and NEXT tasks of a day

Logseq 0.10.15 shows, below today's journal, each map under `:default-queries {:journals [...]}` in the graph's `logseq/config.edn`, in order, and adds no queries of its own when the key is missing ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L211-L226), [`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L335-L345)). It leaves out a query whose result is empty ([`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L188)). The `logseq/config.edn` Logseq writes into a new graph holds two, NOW and NEXT ([`config.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L206-L241)).

The index SHALL answer, for a day, with each journal default query of the garden in config order, each with its title and its outcome: the blocks or pages it matches, or the reason `lsg` can't run it. A garden with no `logseq/config.edn` SHALL get the two queries of Logseq's template; a config with no `:default-queries`, or none under `:journals`, SHALL get none. The title SHALL be the `:title` string, or the text of a `:title` element, as written, emoji included.

A query SHALL run this way:

- A map whose `:query`, `:inputs` and `:result-transform` match the template's NOW or NEXT, ignoring whitespace, SHALL run as that list:
  - NOW SHALL hold each block marked `NOW` or `DOING` on a journal from 14 days before the day through the day itself, sorted by priority: `[#A]`, then `[#B]`, then `[#C]`, then blocks with no priority.
  - NEXT SHALL hold each block marked `NOW`, `LATER` or `TODO` on a journal after the day and before the day 7 days after it, the six days that follow the day.
- A simple query, a `:query` string or list, SHALL run with the evaluator `{{query}}` uses, with the day as today, leaving out a block whose parent matches unless the map sets `:remove-block-children? false`.
- A Datalog `:query` in the subset over pages SHALL run as a `#+BEGIN_QUERY` block's does, and match pages.
- Any other query SHALL give the reason it can't run: the query form `lsg` doesn't support yet, or the read error.

For NOW and NEXT, a block counts as on a journal when its file is in `journals/` and its name is a date in the garden's `:journal/file-name-format`. A block's marker SHALL be read as Logseq reads it: the first word of its first line, after a heading's `#` marks. A block whose parent is in the same list SHALL be left out, as Logseq shows it inside its parent ([`tree.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/tree.cljs#L102-L107)). Each listed block SHALL appear once, with its file, the place of its bullet's `-` and its first line's text after the bullet. Blocks SHALL come in path order and then source order, before NOW's sort by priority, which keeps that order among blocks of one priority.

The queries are about blocks and the pages a query matches, not about which page a name names, so the page cases of the Logseq parity rule apply only through the simple query evaluator, whose own requirements cover them.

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

- **WHEN** the config's `:default-queries` holds a map titled `Doing` whose `:query` is `[:find (pull ?b [*]) :where [?b :block/marker "DOING"]]`
- **THEN** the index answers with a query titled `Doing` whose outcome is a reason that names the form `lsg` can't run yet

#### Scenario: A config without default queries

- **WHEN** `logseq/config.edn` holds `{:journal/page-title-format "yyyy-MM-dd"}` and today's journal holds `- NOW Draft`
- **THEN** the index answers with no queries
