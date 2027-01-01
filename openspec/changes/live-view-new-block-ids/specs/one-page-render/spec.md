## MODIFIED Requirements

### Requirement: Say when the garden must be prepared again

`render_text` SHALL answer `PrepareAgain` with its reason, instead of a page, when the new text changes something the prepared site or another page depends on, which the prepared site cannot reflect without a new preparation:

- `NotPrepared`: `source` is not a page or journal of the prepared site, such as a new file, a file hidden by `:hidden` in `logseq/config.edn`, or a file that shares its title with another and was left out.
- `PageProperties`: the page's leading properties change, such as `title::`, `alias::`, `tags::` or `public::`, or whether the page holds `public:: false` anywhere.
- `PageNames`: the text adds or removes a page name it writes, as a link, a tag, a page-valued property value or a property key whose page Logseq makes, and the name is not this page and resolves to neither a page with a file nor a namespace page; or the text changes how Logseq spells the page's own title, such as by reordering blocks that name the page in different letter case.
- `BlockIds`: the text adds an `id::` that another file of the garden writes anywhere, such as a block that holds it or a page that refers to it; the text gives one `id::` to two blocks; or the prepared page lost an `id::` that an earlier file holds. Any other change to the page's `id::` values renders, because no other prepared page shows a block by an id the prepared garden does not know, and a removed id that another page shows answers `Transcluded`.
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


## ADDED Requirements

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
