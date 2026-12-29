## MODIFIED Requirements

### Requirement: Find references on a query block

`textDocument/references` at a position inside a `#+BEGIN_QUERY` block SHALL answer with the locations of the index's matches for the block, in the negotiated position encoding, in place of page references. When the query finds values instead of blocks or pages, the server SHALL answer with no locations and send a `window/showMessage` info message that holds the query's title and its values, one per line. For a map that does not read, or a Datalog query the index cannot run, the server SHALL answer with an error and send a `window/showMessage` warning that holds the reason.

#### Scenario: On the bullet of a query block

- **WHEN** a client asks for references on the bullet of a block whose map is `{:title "Pears" :query [[Fruit/Pear]]}`
- **THEN** the answer is the same as for `{{query [[Fruit/Pear]]}}`

#### Scenario: A Datalog query over blocks

- **WHEN** a client asks for references on a block whose `:query` is `[:find (pull ?b [*]) :where [?b :block/marker "TODO"]]` and another page holds `- TODO Write`
- **THEN** the answer holds the location of the line `- TODO Write`

#### Scenario: A Datalog query with a rule

- **WHEN** a client asks for references on a block whose `:query` is `[:find (pull ?b [*]) :where (task ?b #{"TODO"})]` and another page holds `- TODO Write`
- **THEN** the answer holds the location of the line `- TODO Write`

#### Scenario: A Datalog query that counts

- **WHEN** a client asks for references on a block titled `Blocks here` whose `:query` is `[:find (count ?b) :in $ ?current-page :where [?p :block/name ?current-page] [?b :block/page ?p]]` with `:inputs [:current-page]`, on a page of three blocks
- **THEN** the answer holds no locations, and the server sends an info message that holds `Blocks here` and `3`

#### Scenario: A Datalog query the index can't run

- **WHEN** a client asks for references on a block whose `:query` reads `:block/created-at`
- **THEN** the server answers with an error whose message names `:block/created-at`

#### Scenario: A map that does not read

- **WHEN** a client asks for references on a block whose map is `{:query (and [[Fruit/Pear]]}`
- **THEN** the server answers with an error whose message starts with `lsg lsp could not run the query`

### Requirement: List the NOW and NEXT tasks

The `initialize` response SHALL list `lsg.nowAndNext` in `executeCommandProvider.commands`. The command SHALL take no argument, or an object whose `date` is a `yyyy-MM-dd` day, and SHALL answer with the results of the index's journal default queries for that day, or for the server's local date without one, query after query in config order. Each block or page a query matches SHALL give an item that holds the `uri` of its file, a `range`, and a `text` made of the query's title, a colon, a space and then the block's first line after the bullet, or the page's title. A block's `range` SHALL run from its bullet to its first line's end; a page's SHALL be the start of its file. A page without a file SHALL give no item. Each value a query finds SHALL give an item with only a `text`: the query's title, a colon, a space and the value. A query `lsg` can't run SHALL give one item with only a `text`: the title, a colon, a space, `lsg can't run this query yet: ` and the reason. The server SHALL read the text of open buffers before it is saved, and SHALL read `logseq/config.edn` again when it changes. An argument that is not an object, and a `date` that is not a `yyyy-MM-dd` day, SHALL get an error.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.nowAndNext`

#### Scenario: A task in progress and a task for tomorrow

- **WHEN** a client runs `lsg.nowAndNext` with `{"date": "2026-12-28"}` in a garden whose config holds Logseq's template queries, `journals/2026_12_28.md` holds `- NOW Draft`, and `journals/2026_12_29.md` holds `- TODO Buy milk`
- **THEN** the answer holds an item with the URI of `journals/2026_12_28.md`, the range of line 0 and the text `🔨 NOW: NOW Draft`, and then an item with the URI of `journals/2026_12_29.md` and the text `📅 NEXT: TODO Buy milk`

#### Scenario: A query the server can't run

- **WHEN** the config's only default query is titled `Open` and its `:query` is a Datalog query that reads `:block/created-at`
- **THEN** the answer holds one item, with no `uri`, whose text starts `Open: lsg can't run this query yet: `

#### Scenario: A query that finds values

- **WHEN** the config's only default query is titled `Open tasks` and its `:query` is `[:find (count ?b) :where [?b :block/marker "TODO"]]`, and the garden holds two TODO blocks
- **THEN** the answer holds one item, with no `uri`, whose text is `Open tasks: 2`

#### Scenario: An unsaved buffer

- **WHEN** a client opens today's journal, types `- NOW Write` without saving, and runs the command
- **THEN** the answer holds the task

#### Scenario: A date that is not a day

- **WHEN** a client runs the command with `{"date": "soon"}`
- **THEN** the server answers with an error
