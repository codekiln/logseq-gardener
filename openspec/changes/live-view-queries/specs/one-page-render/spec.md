## ADDED Requirements

### Requirement: Run the page's own queries against the new text

When the new text shows a query of its own, a `{{query}}` macro or a `#+BEGIN_QUERY` block, or is the build date's journal in a garden with default journal queries, `render_text` SHALL run each such query against the garden's references with the new text in place of the page's file, so its results and its count list the blocks and pages the new text writes, as Logseq 0.10.15 re-runs a query when the blocks it reads change ([`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L92), [`react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/react.cljs#L333)). The answer SHALL be byte for byte the page a fresh preparation of the garden with the new text serves, including the query's results fragment files. A change to the query's own text SHALL show the new query's results. Every other page's query results SHALL stay as the prepared site computed them until the garden is prepared again.

The query evaluator is the one preparation uses, so a query lists the same pages from the new text that it lists after a save. The page cases Logseq parity lists come out as follows:

- a page with a file and a journal with a file: their blocks match from the new text when they are the edited page, and as prepared otherwise;
- a page that only links, tags or a property value name, a journal without a file, and a namespace parent without a file: new text that first names such a page answers `PageNames` before any query runs, and a page already named this way matches as prepared;
- an alias and a page hidden by `public:: false`: a change to either answers `PageProperties`, so a query never runs with a changed alias or visibility; a page `:hidden` hides is in no query's results, before or after a save;
- a name written in a different letter case from the page's title resolves to the same page, as in preparation;
- the pages Logseq makes for property keys and the pages it creates in every graph follow the rule for a page that only links name.

#### Scenario: A query lists a block just typed

- **WHEN** `pages/Banana.md` holds `- TODO buy bananas`, and the new text of `pages/Apple.md` adds `- TODO peel the apple` and `- {{query (task TODO)}}`
- **THEN** `render_text` answers the page, whose query counts 2 results, and the answer matches the fresh preparation

#### Scenario: Typing a new query

- **WHEN** `pages/Apple.md` holds `{{query (task TODO)}}`, and the new text changes it to `{{query (task DONE)}}` and adds `- DONE wash`
- **THEN** the answer matches the fresh preparation, which lists the DONE blocks

#### Scenario: An advanced query

- **WHEN** the new text adds `- LATER slice` and a block with a `#+BEGIN_QUERY` map whose query is `(task LATER)`
- **THEN** the answer matches the fresh preparation

#### Scenario: Today's journal with default queries

- **WHEN** `logseq/config.edn` sets a default journal query `(task TODO DOING)`, and the new text of the build date's journal adds `- DOING write the journal`
- **THEN** `render_text` answers the journal with its default queries under it, and the answer matches the fresh preparation

#### Scenario: Another page's references copy the page's query

- **WHEN** the saved `pages/Apple.md` holds `- see [[Banana]] {{query (task TODO)}}`, and its new text adds `- TODO peel`
- **THEN** `render_text` answers `PrepareAgain` with `Queries`

#### Scenario: Renders on one prepared site

- **WHEN** `render_text` draws `pages/Apple.md` from one text with a query, then from another, then draws another page with a query, then `pages/Apple.md` again
- **THEN** each answer matches the fresh preparation of its own text

#### Scenario: An embed shows another page's query

- **WHEN** `pages/Board.md` holds `{{query (task DONE)}}`, and the new text of `pages/Apple.md` embeds `[[Board]]` and holds a query of its own
- **THEN** `render_text` answers `PrepareAgain` with `Queries`

## MODIFIED Requirements

### Requirement: Say when the garden must be prepared again

`render_text` SHALL answer `PrepareAgain` with its reason, instead of a page, when the new text changes something the prepared site or another page depends on, which the prepared site cannot reflect without a new preparation:

- `NotPrepared`: `source` is not a page or journal of the prepared site, such as a new file, a file hidden by `:hidden` in `logseq/config.edn`, or a file that shares its title with another and was left out.
- `PageProperties`: the page's leading properties change, such as `title::`, `alias::`, `tags::` or `public::`, or whether the page holds `public:: false` anywhere.
- `PageNames`: the text adds or removes a page name it writes, as a link, a tag, a page-valued property value or a property key whose page Logseq makes, and the name is not this page and resolves to neither a page with a file nor a namespace page; or the text changes how Logseq spells the page's own title, such as by reordering blocks that name the page in different letter case.
- `BlockIds`: the page's `id::` values change, or the prepared page lost an `id::` that an earlier file holds.
- `Transcluded`: a block that the page's Linked References or Unlinked References list shows blocks of this page, directly or through other pages, by an embed, or by a block reference to a block whose own lines the text changes.
- `Queries`: the page as rendered from the new text shows a query box that belongs to another page: a query in a block that the page's Linked References or Unlinked References copy, or a query in another page that an embed shows; or, when the new text shows a query of its own, the saved page holds a query in a block, or under a block, that another page's Linked References or Unlinked References list, because that page's copy loads the query's results files that a live render would rewrite. The page's own queries render otherwise, as the requirement "Run the page's own queries against the new text" says.
- `Flashcards`: flashcards are on and the page's card blocks change.
- `Plugins`: the garden has a build plugin that is not first-party, such as a `--plugin` build step or one a program using the SDK adds, because such a plugin reads every page; or the metadata a first-party plugin gives the page from the new text is over the metadata limit.

Each case Logseq parity lists, as `.rulesync/rules/logseq-parity.md` names them, is covered as follows. Logseq 0.10.15 makes a page for every name a link, a tag or a page-valued property writes ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)), so a name that would make a page answers `PageNames`:

- a page with a file and a journal with a file render, as the requirement above shows;
- a page that only links, tags or a property value name, a journal without a file, and a namespace parent without a file have no file to edit, so `render_text` on their paths answers `NotPrepared`; new text that first names such a page answers `PageNames`, and new text that links to a namespace page renders;
- adding or removing an alias answers `PageProperties`;
- a link written in a different letter case from the page's title renders, as the link resolves to the same page;
- a page that `public:: false` hides answers `PageProperties` when the text changes the property, and a page that `:hidden` hides answers `NotPrepared`;
- a new property key whose page does not exist answers `PageNames`, and the pages Logseq creates in every graph, such as `TODO`, follow the rule for a page that only links name.

#### Scenario: A link to a page that does not exist yet

- **WHEN** the new text of `pages/Apple.md` adds `[[Cherry]]`, and no file, alias or namespace page answers to `Cherry`
- **THEN** `render_text` answers `PrepareAgain` with `PageNames`

#### Scenario: A link to an existing page in other letter case

- **WHEN** the new text adds `[[banana]]`, and `pages/Banana.md` exists
- **THEN** `render_text` renders the page, and the answer matches the fresh preparation

#### Scenario: A new alias

- **WHEN** the new text adds `alias:: Pomme` to the page's leading properties
- **THEN** `render_text` answers `PrepareAgain` with `PageProperties`

#### Scenario: A query another page shows

- **WHEN** `pages/Recipes.md` links to `[[Apple]]` in a block whose child holds `{{query (task TODO)}}`, and the new text of `pages/Apple.md` adds a word to a block
- **THEN** `render_text` answers `PrepareAgain` with `Queries`

#### Scenario: A changed block id

- **WHEN** the new text removes an `id::` from a block
- **THEN** `render_text` answers `PrepareAgain` with `BlockIds`

#### Scenario: A block reference from a page the references leave out

- **WHEN** `pages/Quotes.md` refers to a block of `pages/Apple.md` by its `id::` and does not link to `Apple`, and the new text changes that block
- **THEN** `render_text` renders the page, and the answer matches the fresh preparation

#### Scenario: A listed block that shows an unchanged block

- **WHEN** `pages/Quotes.md` links to `[[Apple]]` in a block that refers to a block of `pages/Apple.md`, and the new text changes another block
- **THEN** `render_text` renders the page, and the answer matches the fresh preparation

#### Scenario: A listed block that shows the changed block

- **WHEN** a block of `pages/Quotes.md` links to `[[Apple]]` and refers to the block of `pages/Apple.md` that the new text changes, or `pages/Board.md` embeds `[[Apple]]`
- **THEN** `render_text` answers `PrepareAgain` with `Transcluded`

#### Scenario: Reordering how the page names itself

- **WHEN** `pages/Pear.md` holds `- one [[pear]]` and `- two [[PEAR]]`, and the new text swaps the two blocks
- **THEN** `render_text` answers `PrepareAgain` with `PageNames`

#### Scenario: An outline a first-party plugin starts to serve

- **WHEN** the garden turns on `:podcast-episode`, and the new text of an episode page adds a recording and chapter headings
- **THEN** `render_text` answers the page, whose metadata lists the chapters

#### Scenario: A file the site did not prepare

- **WHEN** `render_text` gets `pages/New.md`, which did not exist when the garden was prepared
- **THEN** it answers `PrepareAgain` with `NotPrepared`

### Requirement: Render as fast as a prepared page

`render_text` SHALL take time that grows with the size of the edited page, not with the number of pages in the garden, except on a page that shows its own queries, whose run reads every page's facts. On such a page, a render after the first for the same page SHALL read again only the edited page's references, so only the query run grows with the garden. On a copy of logseq-encode-garden, the median time to render its largest page from its text with one letter added SHALL be under 50 ms on the computer that measures it, where preparing the site takes seconds. The live web view prototype's timing program SHALL report that median, the 95th percentile, and whether the render matched a fresh preparation of the edited page.

#### Scenario: Timing the largest page

- **WHEN** the timing program runs on a copy of logseq-encode-garden with its largest page and a journal
- **THEN** it reports the median and 95th percentile of `render_text` for each, and that each render matched a fresh preparation

#### Scenario: Timing a page with a query

- **WHEN** the timing program runs on a copy of logseq-encode-garden with a page that shows a query
- **THEN** it reports the median of `render_text` for the page, and each render after the first reuses the references the first one copied
