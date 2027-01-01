## ADDED Requirements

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

## MODIFIED Requirements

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
