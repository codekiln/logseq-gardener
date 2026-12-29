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
- `PageNames`: the text adds or removes a page name it writes, as a link, a tag, a page-valued property value or a property key whose page Logseq makes, and the name is not this page and resolves to neither a page with a file nor a namespace page; or the text changes how Logseq spells the page's own title, such as by reordering blocks that name the page in different letter case.
- `BlockIds`: the page's `id::` values change, or the prepared page lost an `id::` that an earlier file holds.
- `Transcluded`: a block that the page's Linked References or Unlinked References list shows blocks of this page, directly or through other pages, by an embed, or by a block reference to a block whose own lines the text changes.
- `Queries`: the page as rendered from the new text shows a query, including the default journal queries on the build date's journal.
- `Flashcards`: flashcards are on and the page's card blocks change.
- `Plugins`: a build plugin placed rows, anchors or metadata on the page, a first-party plugin would place anchors on the page as the new text writes it, or a build plugin runs an external command.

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

#### Scenario: A query on the page

- **WHEN** the new text holds `{{query (task TODO)}}`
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
- **THEN** `render_text` answers `PrepareAgain` with `Plugins`

#### Scenario: A file the site did not prepare

- **WHEN** `render_text` gets `pages/New.md`, which did not exist when the garden was prepared
- **THEN** it answers `PrepareAgain` with `NotPrepared`

### Requirement: Render as fast as a prepared page

`render_text` SHALL take time that grows with the size of the edited page, not with the number of pages in the garden. On a copy of logseq-encode-garden, the median time to render its largest page from its text with one letter added SHALL be under 50 ms on the computer that measures it, where preparing the site takes seconds. The live web view prototype's timing program SHALL report that median, the 95th percentile, and whether the render matched a fresh preparation of the edited page.

#### Scenario: Timing the largest page

- **WHEN** the timing program runs on a copy of logseq-encode-garden with its largest page and a journal
- **THEN** it reports the median and 95th percentile of `render_text` for each, and that each render matched a fresh preparation
