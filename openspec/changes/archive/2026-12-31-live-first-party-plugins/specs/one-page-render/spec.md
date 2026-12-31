## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Say when the garden must be prepared again

`render_text` SHALL answer `PrepareAgain` with its reason, instead of a page, when the new text changes something the prepared site or another page depends on, which the prepared site cannot reflect without a new preparation:

- `NotPrepared`: `source` is not a page or journal of the prepared site, such as a new file, a file hidden by `:hidden` in `logseq/config.edn`, or a file that shares its title with another and was left out.
- `PageProperties`: the page's leading properties change, such as `title::`, `alias::`, `tags::` or `public::`, or whether the page holds `public:: false` anywhere.
- `PageNames`: the text adds or removes a page name it writes, as a link, a tag, a page-valued property value or a property key whose page Logseq makes, and the name is not this page and resolves to neither a page with a file nor a namespace page; or the text changes how Logseq spells the page's own title, such as by reordering blocks that name the page in different letter case.
- `BlockIds`: the page's `id::` values change, or the prepared page lost an `id::` that an earlier file holds.
- `Transcluded`: a block that the page's Linked References or Unlinked References list shows blocks of this page, directly or through other pages, by an embed, or by a block reference to a block whose own lines the text changes.
- `Queries`: the page as rendered from the new text shows a query, including the default journal queries on the build date's journal.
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
- **THEN** `render_text` answers the page, whose metadata lists the chapters

