## ADDED Requirements

### Requirement: Reading another page

In the live web view, the host SHALL provide `host.getPage(name)`, which returns a promise of the page Logseq 0.10.15's `logseq.Editor.getPage` returns for a string name, or `null`. Logseq finds the page entity whose `:block/name` is the name in lower case ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L542-L548), [model.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1040-L1044)); `lsg` SHALL find a page for every name that the [Logical Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md) rule says exists, with letter case ignored. The page SHALL be `{ name, originalName, "journal?", journalDay, properties, alias, file }`: `name` in lower case, `originalName` as the page's title or first reference spells it, `journalDay` as the number `yyyymmdd` for a journal and `null` otherwise, `properties` as the page's property keys in camel case with their values as text, `alias` as a list of `{ name }`, and `file` as `{ path }` relative to the garden, or `null` when the page has no file. The answer SHALL come from `lsg lsp`'s index, with a page's unsaved Neovim text in place of its file's. A name that is an alias of a page SHALL return the alias's own page, with no file and with `alias` naming the source page and the source's other aliases, as Logseq's graph parser writes the alias page ([extract.cljc](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/extract.cljc#L65-L94)). Today's journal SHALL be found with no file and no link, as Logseq creates it when it starts. A name that is not a string, a name that parses as a uuid, a name with a space at either end, which Logseq keeps in the name, and a name Logseq would not know SHALL return `null`. When the server refuses the request or does not answer, the promise SHALL settle with `null`.

#### Scenario: A page with a file

- **WHEN** a plugin calls `host.getPage("project alpha")` and the garden has `pages/Project Alpha.md` with the page property `status:: active`
- **THEN** the promise settles with `name: "project alpha"`, `originalName: "Project Alpha"`, `"journal?": false`, `properties: { status: "active" }` and `file: { path: "pages/Project Alpha.md" }`

#### Scenario: A page that only links name

- **WHEN** a block writes `[[Someday]]`, no file has that title, and a plugin calls `host.getPage("Someday")`
- **THEN** the promise settles with `name: "someday"`, `originalName: "Someday"` and `file: null`

#### Scenario: A page that only tags name

- **WHEN** a block writes `#reading`, no file has that title, and a plugin calls `host.getPage("reading")`
- **THEN** the promise settles with `name: "reading"` and `file: null`

#### Scenario: A page that only a property value names

- **WHEN** a block writes `type:: [[Book]]`, no file has that title, and a plugin calls `host.getPage("book")`
- **THEN** the promise settles with `name: "book"` and `file: null`

#### Scenario: An alias

- **WHEN** `pages/Project Alpha.md` starts with `alias:: PA` and a plugin calls `host.getPage("pa")`
- **THEN** the promise settles with `name: "pa"`, `originalName: "PA"`, `file: null` and `alias: [{ name: "project alpha" }]`

#### Scenario: A namespace parent with no file

- **WHEN** the garden has `pages/Project___Alpha.md`, no file has the title `Project`, and a plugin calls `host.getPage("project")`
- **THEN** the promise settles with `name: "project"` and `file: null`

#### Scenario: A journal with a file and one without

- **WHEN** the garden has `journals/2026_12_31.md`, a block links `[[Jan 2nd, 2027]]`, no file holds that journal, and a plugin calls `host.getPage` with each journal's title in the garden's date format
- **THEN** the first settles with `"journal?": true`, `journalDay: 20261231` and the journal's file, and the second with `"journal?": true`, `journalDay: 20270102` and `file: null`

#### Scenario: A journal's date spelled another way

- **WHEN** the garden titles journals `yyyy-MM-dd EEE` and a plugin calls `host.getPage("Dec 31st, 2026")` and `host.getPage("2026-12-31 Thu")`
- **THEN** the first settles with `null`, since Logseq names the journal only by its title, and the second with the journal of `journals/2026_12_31.md`

#### Scenario: A name in a different letter case

- **WHEN** a plugin calls `host.getPage("PROJECT ALPHA")`
- **THEN** the promise settles with the page of `pages/Project Alpha.md`, with `originalName: "Project Alpha"`

#### Scenario: A hidden page

- **WHEN** `pages/Private.md` has `public:: false`, `logseq/config.edn` hides the folder `pages/drafts` with `:hidden`, and a plugin asks for `Private` and for the title of a page in `pages/drafts`
- **THEN** the first settles with the page of `pages/Private.md`, as Logseq's editor shows a page that publishing leaves out, and the second with `null`, since Logseq leaves a hidden folder out of the graph

#### Scenario: Property key pages and built-in pages

- **WHEN** a block writes `status:: done`, no file has the title `status` or `TODO`, and a plugin calls `host.getPage("status")` and `host.getPage("todo")`
- **THEN** each promise settles with a page with `file: null`

#### Scenario: Today's journal

- **WHEN** no file holds today's journal and no block links it, and a plugin calls `host.getPage` with today's journal title
- **THEN** the promise settles with `"journal?": true` and `file: null`

#### Scenario: A name Logseq does not know

- **WHEN** a plugin calls `host.getPage` with a name no page, link, tag, property, alias or namespace in the garden uses, or with a uuid
- **THEN** the promise settles with `null`

#### Scenario: Unsaved text

- **WHEN** the person adds `status:: paused` to the properties of `Project Alpha` in Neovim without saving, and a plugin calls `host.getPage("Project Alpha")`
- **THEN** `properties.status` is `"paused"`

### Requirement: Reading another page's blocks

In the live web view, the host SHALL provide `host.getPageBlocksTree(name)`, which returns a promise of the blocks of the page `host.getPage(name)` finds, as a tree, as Logseq 0.10.15's `logseq.Editor.getPageBlocksTree` does ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L770-L776)), or `null` when `host.getPage` would return `null` or the server refuses or does not answer. A page with no file, an alias's page included, SHALL have an empty list. The blocks SHALL come from the page's text, with unsaved Neovim text in place of its file's: each bullet starts a block, a `- ` line inside a code fence starts none, and a block's children are the blocks indented under it. Text before the first bullet SHALL form a first block with `"preBlock?": true`. Each block SHALL be `{ content, properties, uuid, children, block }`: `content` is the block's own text as `host.text` returns it; `properties` holds its property keys in camel case with their values as text; `uuid` is the value of its `id::` in lower case, or `null`; and `block` is a block name. On the page the live view shows, while an editor has that page open, the name of each bulleted block SHALL be `{ uuid, line, version }` with the block's first line and the page's version, which `host.text` and `host.edit` accept. On another page, and for the block before the first bullet, it SHALL be `{ uuid, line: null, version: null }`.

#### Scenario: A page's open tasks

- **WHEN** `pages/Project Alpha.md` holds `- Tasks` with the children `- TODO Write the plan` and `- DONE Pick a name`, and a plugin calls `host.getPageBlocksTree("project alpha")` from another page
- **THEN** the promise settles with one block whose `content` is `Tasks` and whose `children` hold two blocks with the `content` `TODO Write the plan` and `DONE Pick a name`, each with `block.line` `null`

#### Scenario: Page properties and block properties

- **WHEN** the page starts with `status:: active` before its first bullet, and a block has the property line `due-date:: [[Jan 2nd, 2027]]` and `id:: 6512A0F4-0000-4000-8000-000000000009`
- **THEN** the first block has `"preBlock?": true` and `properties: { status: "active" }`, and the other block has `properties` with `dueDate: "[[Jan 2nd, 2027]]"` and `uuid: "6512a0f4-0000-4000-8000-000000000009"`

#### Scenario: The open page's blocks can be edited

- **WHEN** a plugin on the page Fruit calls `host.getPageBlocksTree("Fruit")`, then passes a block's `block` to `host.edit` with new text
- **THEN** each block's name carries its line and the page's version, and the edit lands in the Neovim buffer

#### Scenario: A page with no file

- **WHEN** a plugin calls `host.getPageBlocksTree` with the name of a page that only links name, or with an alias
- **THEN** the promise settles with an empty list

#### Scenario: A name Logseq does not know

- **WHEN** a plugin calls `host.getPageBlocksTree` with a name `host.getPage` answers `null` for
- **THEN** the promise settles with `null`
