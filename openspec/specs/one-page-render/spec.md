# one-page-render Specification

## Purpose

Render one page of a prepared preview site from new text, such as an editor buffer that has not been saved, byte for byte as a fresh preparation would serve it, say when an edit needs a new preparation instead, and render fast enough for a live view to redraw the page after each keystroke.

## Requirements

### Requirement: Render a prepared page from new text

The SDK's `PreviewSite`, which `preview_site` hands its caller once the garden is prepared, SHALL offer `render_text(source, text)`, where `source` is a path relative to the garden root, such as `pages/Recipes.md`, and `text` is the page's new Markdown, such as an editor buffer that has not been saved. When the render succeeds, the answer SHALL be byte for byte the HTML that `PreviewSite::get` returns for the page's route after `preview_site` prepares the same garden with `text` in the file at `source`, with the same options. The render SHALL read no other file of the garden, SHALL leave the prepared site unchanged, and SHALL make the files the rendered page names, such as its reference fragments and copied assets, available from `PreviewSite::get`.

#### Scenario: Typing inside a block

- **WHEN** a prepared garden holds `pages/Apple.md`, which other pages link to, and `render_text` gets the page's text with a word added to one block
- **THEN** the answer is the page that a fresh preparation of the garden with that text serves at the route of `pages/Apple.md`

#### Scenario: Adding a block moves the page's anchors

- **WHEN** `pages/Apple.md` holds a block with an `id::` that the page itself refers to, and the new text adds a block above it and a block that links to `[[Banana]]`, a page with a file
- **THEN** the answer matches the fresh preparation, including the block's new position and the anchors linked references open, with and without search

#### Scenario: A journal

- **WHEN** the new text is for `journals/2026_12_28.md`, a journal of the prepared garden other than the build date's
- **THEN** the answer matches the fresh preparation's page at the journal's route

#### Scenario: The prepared site stays as it was

- **WHEN** `render_text` has answered for a page, and the caller then asks `get` for the page's route
- **THEN** `get` answers with the page as prepared from the file on disk

### Requirement: Say when the garden must be prepared again

`render_text` SHALL answer `PrepareAgain` with its reason, instead of a page, when the new text changes something the prepared site or another page depends on, which the prepared site cannot reflect without a new preparation:

- `NotPrepared`: `source` is not a page or journal of the prepared site, such as a new file, a file hidden by `:hidden` in `logseq/config.edn`, or a file that shares its title with another and was left out.
- `PageProperties`: the page's leading properties change, such as `title::`, `alias::`, `tags::` or `public::`, or whether the page holds `public:: false` anywhere.
- `PageNames`: the text removes a page name it writes, as a link, a tag, a page-valued property value or a property key whose page Logseq makes, and the name is not this page and resolves to neither a page with a file nor a namespace page; the text adds a name that resolves to a page with no file that other pages name, and spells it in any place other than as that page's title, because a new spelling may retitle the page; the text adds a name that no page answers to, and the page Logseq would make for it could change another page or take its title from another file, as the requirement "Draw a link to a new page" lists; or the text changes how Logseq spells the page's own title, such as by reordering blocks that name the page in different letter case.
- `BlockIds`: the text adds an `id::` that another file of the garden writes anywhere, such as a block that holds it or a page that refers to it; the text gives one `id::` to two blocks; or the prepared page lost an `id::` that an earlier file holds. Any other change to the page's `id::` values renders, because no other prepared page shows a block by an id the prepared garden does not know, and a removed id that another page shows answers `Transcluded`.
- `Transcluded`: a block that the page's Linked References or Unlinked References list shows blocks of this page, directly or through other pages, by an embed, or by a block reference to a block whose own lines the text changes.
- `Queries`: the page as rendered from the new text shows a query box that belongs to another page: a query in a block that the page's Linked References or Unlinked References copy, or a query in another page that an embed shows; or, when the new text shows a query of its own, the saved page holds a query in a block, or under a block, that another page's Linked References or Unlinked References list, because that page's copy loads the query's results files that a live render would rewrite. The page's own queries render otherwise, as the requirement "Run the page's own queries against the new text" says.
- `Flashcards`: flashcards are on and the page's card blocks change.
- `Plugins`: the garden has a build plugin that is not first-party, such as a `--plugin` build step or one a program using the SDK adds, because such a plugin reads every page; or the metadata a first-party plugin gives the page from the new text is over the metadata limit.

Each case Logseq parity lists, as `.rulesync/rules/logseq-parity.md` names them, is covered as follows. Logseq 0.10.15 makes a page for every name a link, a tag or a page-valued property writes ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)), so a name that makes a new page renders as the requirement "Draw a link to a new page" says, and otherwise answers `PageNames`:

- a page with a file and a journal with a file render, as the requirement above shows;
- a page that only links, tags or a property value name, a journal without a file, and a namespace parent without a file have no file to edit, so `render_text` on their paths answers `NotPrepared`; new text that first names an existing page of this kind answers `PageNames` unless it spells the name exactly as that page's title, new text that names a page of this kind that does not exist yet renders as the requirement "Draw a link to a new page" says, and new text that links to a namespace page renders;
- adding or removing an alias answers `PageProperties`;
- a link written in a different letter case from the page's title renders, as the link resolves to the same page;
- a page that `public:: false` hides answers `PageProperties` when the text changes the property, and a page that `:hidden` hides answers `NotPrepared`;
- a new property key whose page does not exist renders as a new page, and the pages Logseq creates in every graph, such as `TODO`, follow the rule for a page that only links name.

#### Scenario: A link to a page that does not exist yet

- **WHEN** the new text of `pages/Apple.md` adds `[[Cherry]]`, and no file, alias or namespace page answers to `Cherry`
- **THEN** `render_text` renders the page with a link to the page `Cherry`, and the answer matches the fresh preparation

#### Scenario: A link to an existing page in other letter case

- **WHEN** the new text adds `[[banana]]`, and `pages/Banana.md` exists
- **THEN** `render_text` renders the page, and the answer matches the fresh preparation

#### Scenario: A new alias

- **WHEN** the new text adds `alias:: Pomme` to the page's leading properties
- **THEN** `render_text` answers `PrepareAgain` with `PageProperties`

#### Scenario: A query another page shows

- **WHEN** `pages/Recipes.md` links to `[[Apple]]` in a block whose child holds `{{query (task TODO)}}`, and the new text of `pages/Apple.md` adds a word to a block
- **THEN** `render_text` answers `PrepareAgain` with `Queries`

#### Scenario: A new block id

- **WHEN** the new text gives a block of `pages/Apple.md` a new `id::` and another block of the page refers to it with `((id))`
- **THEN** `render_text` renders the page, the reference shows the block's text, and the answer matches the fresh preparation

#### Scenario: A removed block id

- **WHEN** the new text removes an `id::` that no other page refers to
- **THEN** `render_text` renders the page, and the answer matches the fresh preparation

#### Scenario: A new id that another page already refers to

- **WHEN** `pages/Quotes.md` refers to `((id))`, which no block holds, and the new text of `pages/Apple.md` gives a block that `id::`
- **THEN** `render_text` answers `PrepareAgain` with `BlockIds`

#### Scenario: A new id that another block holds

- **WHEN** the new text gives a block the `id::` of a block of `pages/Banana.md`
- **THEN** `render_text` answers `PrepareAgain` with `BlockIds`

#### Scenario: One new id on two blocks

- **WHEN** the new text gives two blocks the same new `id::`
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

### Requirement: Draw a link to a new page

When the new text adds a name, as a link, a tag, a page-valued property value or a property key whose page Logseq makes, that no page of the prepared garden answers to, `render_text` SHALL draw the page as a fresh preparation with the new text draws it: with a page with no file for the name, at the route preparation gives that page, as Logseq 0.10.15 makes the page as soon as a block names it ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)). The answer SHALL be byte for byte the page that fresh preparation serves, and the prepared site SHALL stay unchanged. Each namespace parent of the name that no page answers to SHALL get a page the same way.

When the new text adds a name for a page with no file that other pages already name, and writes the name only as that page's title, `render_text` SHALL draw the link to that page, because the new text can't change its title.

`render_text` SHALL answer `PrepareAgain` with `PageNames` instead when:

- another file of the garden writes the name or is the journal it names, because the file Logseq reads first spells the new page's title;
- a withheld page answers to the name;
- the new page's route is another page's, or, with readable URLs, its path is a name the build writes at the output root, holds an `index.html` segment, is another page's path or folder in any letter case, or sits in a folder that another page or another new page spells in other letter case;
- the name sits under the page's own title or an alias, as `[[Apple/Core]]` does on `Apple`, because the new page joins the page's hierarchy;
- the name is written only in the values of hidden properties, which make no page;
- a query the page shows answers with pages, because its results may list the new page.

A query the page shows that answers with blocks SHALL run with the new pages, so a block that links a new page is listed and drawn as a fresh preparation lists and draws it, on today's journal with the garden's default queries too.

The render's time SHALL still grow with the size of the edited page, apart from a copy of the garden's page names the first time the page names a new page, which later renders of the same page reuse.

The page cases Logseq parity lists come out as follows:

- a page with a file, an alias, a journal with a file and a namespace parent with a file are pages that answer to the name, so this requirement does not apply;
- a page that only a link names, a page that only a tag names and a page that only a property value names draw as new pages;
- a namespace name whose parent has no file draws with a new page for the name and for each parent that no page answers to;
- a journal date with no file draws as a new journal page, titled as the garden's journal title format writes the date;
- a name in another letter case than an existing page's title resolves to that page, so this requirement does not apply; a page that writes a new name in two spellings titles it with the spelling Logseq's parser keeps;
- a page hidden by `public:: false` has a file, so this requirement does not apply: the name renders when the prepared site publishes the page, as the live view's preview of every page does, and waits when the page is withheld; a page hidden by `:hidden` is not loaded, so its name draws as a new page;
- a new property key draws as a new page named by the key in lower case; the pages Logseq creates in every graph, such as `TODO`, follow the rule for a page that only links name.

#### Scenario: A new tag, property value or property key

- **WHEN** the new text of `pages/Apple.md` adds `#Cherry`, a block property `kind:: [[Cherry]]`, or a block property with the new key `colour::`
- **THEN** `render_text` renders the page, and the answer matches the fresh preparation

#### Scenario: A page with no file that other pages name

- **WHEN** `pages/Banana.md` links to `[[Fig]]`, no file answers to `Fig`, and the new text of `pages/Apple.md` adds `[[Fig]]`
- **THEN** `render_text` renders the page with a link to `Fig`, and the answer matches the fresh preparation

#### Scenario: A page with no file in a new spelling

- **WHEN** `pages/Banana.md` links to `[[Fig]]`, no file answers to `Fig`, and the new text of `pages/Apple.md` adds `[[fig]]`
- **THEN** `render_text` answers `PrepareAgain` with `PageNames`

#### Scenario: A namespace name whose parent has no file

- **WHEN** the new text adds `[[Stone/Cherry]]`, and no page answers to `Stone` or `Stone/Cherry`
- **THEN** `render_text` renders the page with a link to `Stone/Cherry`, and the answer matches the fresh preparation

#### Scenario: A journal date with no file

- **WHEN** the new text adds `[[Jan 2nd, 2027]]`, and no journal file has that date
- **THEN** `render_text` renders the page with a link to the journal page, and the answer matches the fresh preparation

#### Scenario: Typing a new name one letter at a time

- **WHEN** `render_text` renders the page from text that adds `[[Ch]]`, then `[[Che]]`, then `[[Stone/Cherry]]`, then `[[Cherry]]`, on one prepared site
- **THEN** the last answer matches the fresh preparation of the text with `[[Cherry]]`

#### Scenario: A new page that would respell a folder

- **WHEN** `pages/Fruit___Citrus.md` exists, the garden uses readable URLs, and the new text adds `[[fruit/Lime]]`
- **THEN** `render_text` answers `PrepareAgain` with `PageNames`

#### Scenario: A new page at a reserved address

- **WHEN** the garden uses readable URLs and the new text adds `[[Assets]]`
- **THEN** `render_text` answers `PrepareAgain` with `PageNames`

#### Scenario: A new page under the page's own title

- **WHEN** the new text of `pages/Apple.md` adds `[[Apple/Core]]`
- **THEN** `render_text` answers `PrepareAgain` with `PageNames`

#### Scenario: A new page on a page whose query lists pages

- **WHEN** `pages/Board.md` holds `{{query (namespace Stone)}}`, and its new text adds `[[Elderberry]]`
- **THEN** `render_text` answers `PrepareAgain` with `PageNames`

#### Scenario: A new page on today's journal with default queries

- **WHEN** the garden's `:default-queries` list tasks, and the new text of today's journal adds `- DOING plant a [[Cherry]] tree`
- **THEN** `render_text` renders the journal with the link to `Cherry` and the task in the query's results, and the answer matches the fresh preparation

#### Scenario: A new page under a slash alias

- **WHEN** `pages/Pear.md` holds `alias:: Fruit/Pear` and no page sits under `Pear`, and the new text adds `[[Fruit/Pear/Seed]]`
- **THEN** `render_text` answers `PrepareAgain` with `PageNames`

### Requirement: Run the page's own queries against the new text

When the new text shows a query of its own, a `{{query}}` macro or a `#+BEGIN_QUERY` block, or is the build date's journal in a garden with default journal queries, `render_text` SHALL run each such query against the garden's references with the new text in place of the page's file, so its results and its count list the blocks and pages the new text writes, as Logseq 0.10.15 re-runs a query when the blocks it reads change ([`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L92), [`react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/react.cljs#L333)). The answer SHALL be byte for byte the page a fresh preparation of the garden with the new text serves, including the query's results fragment files. A change to the query's own text SHALL show the new query's results. Every other page's query results SHALL stay as the prepared site computed them until the garden is prepared again.

The query evaluator is the one preparation uses, so a query lists the same pages from the new text that it lists after a save. The page cases Logseq parity lists come out as follows:

- a page with a file and a journal with a file: their blocks match from the new text when they are the edited page, and as prepared otherwise;
- a page that only links, tags or a property value name, a journal without a file, and a namespace parent without a file: new text that first names such a page runs the page's queries with the new page, as the requirement "Draw a link to a new page" says, or answers `PageNames` before any query runs when that requirement says it waits, and a page already named this way matches as prepared;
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

### Requirement: Render as fast as a prepared page

`render_text` SHALL take time that grows with the size of the edited page, not with the number of pages in the garden, except on a page that shows its own queries, whose run reads every page's facts. On such a page, a render after the first for the same page SHALL read again only the edited page's references, so only the query run grows with the garden. On a copy of logseq-encode-garden, the median time to render its largest page from its text with one letter added SHALL be under 50 ms on the computer that measures it, where preparing the site takes seconds. The live web view prototype's timing program SHALL report that median, the 95th percentile, and whether the render matched a fresh preparation of the edited page.

#### Scenario: Timing the largest page

- **WHEN** the timing program runs on a copy of logseq-encode-garden with its largest page and a journal
- **THEN** it reports the median and 95th percentile of `render_text` for each, and that each render matched a fresh preparation

#### Scenario: Timing a page with a query

- **WHEN** the timing program runs on a copy of logseq-encode-garden with a page that shows a query
- **THEN** it reports the median of `render_text` for the page, and each render after the first reuses the references the first one copied

### Requirement: Draw a page that first-party plugins serve

When the garden has no build plugin other than the first-party plugins that `:lsg/plugins` turns on, `render_text` SHALL draw a page from new text even when a first-party build step contributed metadata or anchors to the page. It SHALL run each first-party build step on the edited page alone, give the step the prepared site's other pages only through a lookup by route, and use the metadata and `source-block` anchors the step gives that page, so the page matches what a fresh preparation of the edited text would draw for it. When the metadata a step gives the page is over the metadata limit with the page's visible plugin properties, `render_text` SHALL answer `PrepareAgain` with `Plugins`, so the save reports it. The time `render_text` takes SHALL still grow with the size of the edited page, not with the number of pages.

A first-party step chooses pages by their properties and outline, never by which pages link where, so the page cases Logseq parity lists change nothing here: a page with a file and a journal with a file draw as above; a page with no file has no text to edit and answers `NotPrepared`; an alias, `public:: false` or a different letter case changes the page's leading properties or names and answers as the requirement "Say when the garden must be prepared again" says.

#### Scenario: Typing on a page with a maturity

- **WHEN** the garden turns on `:page-maturity`, `pages/Fruit.md` starts with `maturity:: budding`, and its new text adds a letter to a block
- **THEN** `render_text` answers the page, which shows the letter and whose head names the `page-maturity` plugin with the stage `budding`

#### Scenario: Chapters added to an episode

- **WHEN** the garden turns on `:podcast-episode`, an episode page with a recording gets a new chapter heading in its new text
- **THEN** `render_text` answers the page, whose metadata lists the new chapter and which carries the anchor of the new chapter's block

#### Scenario: A Set's tracks

- **WHEN** the garden turns on `:ableton-set` and the new text of a Set page adds a block to the Set
- **THEN** `render_text` answers the page, whose metadata still lists the tracks the Set embeds

### Requirement: Show other pages' blocks from their unsaved text

`PreviewSite` SHALL offer `render_text_with(source, text, unsaved)`, which renders as `render_text(source, text)` does, where `unsaved` lists other pages of the prepared garden with their new text, such as the other open buffers of an editor. A block reference `((id))` and a block or page embed on the rendered page SHALL resolve against the blocks of each page in `unsaved` as its new text holds them, as Logseq 0.10.15 draws a reference from the block in its database, which an edit updates before any save ([`block-reference`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L866-L871), [`set-blocks-id!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L955-L972)). An id that the new text of a page in `unsaved` adds SHALL name its block unless another block of the garden holds the same id, and then it SHALL name no block, as two blocks with one id do in a prepared garden. A path in `unsaved` that is not a page of the prepared site, or that is `source`, SHALL be ignored. Every other part of the page, such as its Linked References, SHALL read the other pages as prepared. `render_text(source, text)` SHALL answer as `render_text_with(source, text, [])`.

When the rendered page's text holds no block reference and no embed, the answer SHALL be the same as with no `unsaved` pages. When the pages in `unsaved` change only their `id::` values and the text of the blocks the page refers to or embeds, the answer SHALL be byte for byte the page that a fresh preparation of the garden with every text in its file serves.

Block references make no page, so the page cases of the Logseq parity rule don't apply, except a page embed, which resolves by the prepared names as before.

#### Scenario: A reference to an id only another page's new text holds

- **WHEN** `pages/Pie.md` gains `id:: uuid` under the block `- apple pie recipe` only in its unsaved text, and the new text of `pages/Apple.md` holds `((uuid))`
- **THEN** `render_text_with` for `pages/Apple.md` with the unsaved text of `pages/Pie.md` draws the reference as `apple pie recipe`, and the answer matches a fresh preparation with both texts in their files

#### Scenario: A block embed from another page's new text

- **WHEN** the new text of `pages/Apple.md` holds `{{embed ((uuid))}}`, and only the unsaved text of `pages/Pie.md` gives a block that id
- **THEN** the embed shows that block and its children from the unsaved text

#### Scenario: The same reference without the other page's text

- **WHEN** `render_text` gets the same text of `pages/Apple.md` with no unsaved pages
- **THEN** the reference draws as the raw `((uuid))`, as a fresh preparation of the saved `pages/Pie.md` draws it

### Requirement: Draw a new page that new text names

`PreviewSite::render_new_page` SHALL take a source path, its new text, other pages' unsaved text and a route, and, when `render_text` with that text gives a new page that route, SHALL answer the new page's title and the bytes a fresh preparation of the garden with the new text serves at that route, reading other pages as `render_text_with` reads them, as Logseq 0.10.15 opens a page as soon as a block names it ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)). The page SHALL show the tagged pages, linked references and unlinked mentions that preparation shows, and the files it loads, such as its reference fragments, SHALL become available from `get`. The prepared site SHALL keep serving every other route as prepared.

The page's Hierarchy section SHALL list the new pages of the text as a fresh preparation lists them, such as `Cherry/Pit` on `Cherry` when the text names both.

`render_new_page` SHALL answer nothing when `render_text` answers `PrepareAgain` for the text, when the text gives no new page that route, or when the new text holds a query or a `{{cards}}` deck, whose blocks the new page's references would show with the old text's results.

The page cases Logseq parity lists come out as follows:

- a page with a file, an alias, a journal with a file and a namespace parent with a file are pages the prepared site serves, so this requirement does not apply;
- a page that only a link names, a page that only a tag names and a page that only a property value names draw as new pages, the tag's page listing the edited page among its tagged pages;
- a namespace name whose parent has no file draws the name's page and each new parent's page;
- a journal date with no file draws as a new journal page, with no hierarchy section, as preparation draws it;
- a name in another letter case than an existing page's title resolves to that page, so this requirement does not apply;
- a page hidden by `public:: false` or by `:hidden` follows `Draw a link to a new page`: a name that waits there answers nothing here;
- a new property key's page and the pages Logseq creates in every graph, such as `TODO`, follow the rule for a page that only links name.

#### Scenario: A new link's page

- **WHEN** the new text of `pages/Apple.md` adds `- plant a [[Cherry]] tree`, no page answers to `Cherry`, and `pages/Banana.md` mentions `cherry` in plain text
- **THEN** `render_new_page` answers `Cherry` and the page at the route `render_text` gave it, with the block of `pages/Apple.md` in its linked references and `pages/Banana.md` in its unlinked mentions, matching the fresh preparation byte for byte

#### Scenario: A new namespace name

- **WHEN** the new text adds `[[Stone/Cherry]]`, and no page answers to `Stone` or `Stone/Cherry`
- **THEN** `render_new_page` answers both pages at their routes, each with its Hierarchy section, matching the fresh preparation

#### Scenario: A new journal date

- **WHEN** the new text adds `[[Jan 2nd, 2027]]`, and no journal file has that date
- **THEN** `render_new_page` answers the journal page at its route, matching the fresh preparation

#### Scenario: A route the text doesn't give

- **WHEN** the route is not one `render_text` gave a new page of the text, or the text waits for a save
- **THEN** `render_new_page` answers nothing
