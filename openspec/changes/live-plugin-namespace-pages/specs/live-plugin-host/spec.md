## ADDED Requirements

### Requirement: Listing the pages in a namespace

In the live web view, the host SHALL provide `host.getPagesFromNamespace(ns)` and `host.getPagesTreeFromNamespace(ns)`, as Logseq 0.10.15's `logseq.Editor.getPagesFromNamespace` and `getPagesTreeFromNamespace` do ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L787-L797)). Logseq finds the page whose `:block/name` is `ns` in lower case and answers every page below it at every level, following the recursive `namespace` rule ([model.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1545-L1579), [rules.cljc](https://github.com/logseq/logseq/blob/0.10.15/deps/db/src/logseq/db/rules.cljc)). `host.getPagesFromNamespace(ns)` SHALL return a promise of a list of every page below `ns`, at every level; `host.getPagesTreeFromNamespace(ns)` SHALL return a promise of the pages directly below `ns`, each with `children`, the pages directly below it, in the same form, and `children` SHALL be an empty list for a page with nothing below it. Each level of the tree SHALL be sorted by name in lower case, as Logseq's `tree` sorts by `:block/name`, and the flat list SHALL be in the order of the tree read from top to bottom, each page before the pages below it. The pages SHALL be those the `{{namespace}}` hover in `lsg lsp` lists for `ns`: pages with a file, namespace parents with no file, and names only a link, tag or property value writes, with letter case ignored. Each page SHALL have the shape `host.getPage` returns for its name, plus `namespace: { name }`, the lower-case name of the page directly above it, where Logseq gives a database id. A string that names no namespace, such as a page with nothing below it or a name no page has, SHALL give an empty list, as Logseq does. A name that is not a string, a refusal or no answer from the server SHALL give `null`. Each answer SHALL be frozen through, as `host.getPage`'s is. A published site's host SHALL NOT provide either call.

The pages the [Logseq parity](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/logseq-parity.md) rule lists are covered by the scenarios below, except these: an alias is its own page in Logseq, so its name lists the pages whose names start with the alias and `/`, as any other name does; and the pages Logseq makes for property keys and in every graph, such as `TODO` and `Contents`, have no `/` in their names, so none is below a namespace. A property key with `/` in it, which Logseq would place in a namespace, is left out, as the `{{namespace}}` hover leaves it out.

#### Scenario: Every level, flat

- **WHEN** the garden has `pages/Books.md`, `pages/Books___Fiction.md` and `pages/Books___Fiction___Dune.md`, and a plugin calls `host.getPagesFromNamespace("Books")`
- **THEN** the promise settles with the pages `books/fiction` and `books/fiction/dune`, in that order, the first with `namespace: { name: "books" }` and the second with `namespace: { name: "books/fiction" }`

#### Scenario: Every level, as a tree

- **WHEN** the same garden, and a plugin calls `host.getPagesTreeFromNamespace("Books")`
- **THEN** the promise settles with one page, `books/fiction`, whose `children` hold `books/fiction/dune`, whose `children` are empty

#### Scenario: A page in host.getPage's shape

- **WHEN** `pages/Books___Fiction___Dune.md` has the page property `rating:: 5`, and a plugin lists the namespace `Books`
- **THEN** the page `books/fiction/dune` has `originalName: "Books/Fiction/Dune"`, `properties: { rating: "5" }` and `file: { path: "pages/Books___Fiction___Dune.md" }`

#### Scenario: A namespace parent with no file

- **WHEN** the garden has `pages/Books___Fiction___Dune.md` and no file titled `Books` or `Books/Fiction`, and a plugin calls `host.getPagesFromNamespace("books")`
- **THEN** the promise settles with `books/fiction`, with `file: null`, and `books/fiction/dune`

#### Scenario: Names only a link, tag or property value writes

- **WHEN** blocks write `[[Books/Dune]]`, `#[[Books/Emma]]` and `read:: [[Books/Ulysses]]`, no file has those titles, and a plugin calls `host.getPagesFromNamespace("Books")`
- **THEN** the promise settles with `books/dune`, `books/emma` and `books/ulysses`, each with `file: null` and `originalName` as the link spells it

#### Scenario: A name in a different letter case

- **WHEN** the garden has `pages/Books___Fiction.md` and a plugin calls `host.getPagesFromNamespace("BOOKS")`
- **THEN** the promise settles with `books/fiction`, with `originalName: "Books/Fiction"`

#### Scenario: A page hidden by public false or by hidden

- **WHEN** `pages/Books___Secret.md` has `public:: false`, `logseq/config.edn` hides `pages/drafts` with `:hidden`, `pages/drafts/Books___Draft.md` exists and no block links `Books/Draft`, and a plugin lists the namespace `Books`
- **THEN** the answer holds `books/secret`, as Logseq's editor shows a page that publishing leaves out, and no `books/draft`, since Logseq leaves a hidden folder out of the graph

#### Scenario: A journal

- **WHEN** the garden has `journals/2026_12_31.md` and no page's name starts with that journal's title and `/`, and a plugin calls `host.getPagesFromNamespace` with the journal's title
- **THEN** the promise settles with an empty list, and no journal appears below any namespace, since the garden's date format writes no `/` in a journal's title

#### Scenario: A page with nothing below it, and an unknown name

- **WHEN** a plugin calls `host.getPagesFromNamespace("Books/Fiction/Dune")`, whose page has nothing below it, and `host.getPagesTreeFromNamespace("Nowhere")`, a name no page has
- **THEN** each promise settles with an empty list

#### Scenario: Not a string

- **WHEN** a plugin calls `host.getPagesFromNamespace()` or `host.getPagesTreeFromNamespace(42)`
- **THEN** each promise settles with `null` and the host sends no request

#### Scenario: Unsaved text

- **WHEN** the person adds `rating:: 4` to `Books/Fiction/Dune` in Neovim without saving, and a plugin lists the namespace `Books`
- **THEN** the page `books/fiction/dune` has `properties.rating` `"4"`

#### Scenario: The published site

- **WHEN** a plugin runs on a page of a published site
- **THEN** its host object has neither `getPagesFromNamespace` nor `getPagesTreeFromNamespace`
