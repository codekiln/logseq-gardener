## ADDED Requirements

### Requirement: Making a page from a plugin

In the live web view, the host SHALL provide `host.createPage(name, properties, options)`, as Logseq 0.10.15's `logseq.Editor.createPage` makes a page ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L555-L570), [page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L125-L175)). It SHALL return a promise of the page in the shape `host.getPage` returns, or `null`. When `host.getPage` would find a page for `name`, or for the title Logseq cleans from it by trimming it and taking off `[[ ]]`, leading `#` and slashes at either end, the call SHALL answer with that page and change nothing. Otherwise, when `properties` holds at least one property, `lsg lsp` SHALL write the file Logseq writes for the new page, at the path a link to the page opens: the property lines, each key in lower case with spaces as `-` and a list value as its distinct items in `[[ ]]` joined with `, `, then, unless `options.createFirstBlock` is `false`, an empty line and `-`. A call without properties SHALL write no file, as Logseq writes none for a page whose only block is empty ([file.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/file.cljs#L45-L70)). The answer SHALL be the new page, with its file when one was written. Unless `options.redirect` is `false`, the Neovim that leads the view SHALL open the page's file while following is on, as a click on a link to it does, and the browser SHALL go to the page when the page has a route. The call SHALL answer `null` and write nothing when the name is empty after cleaning, when `options.format` is given and is not `markdown`, when a file already exists at the path, or when a Neovim buffer holds the path. A property whose key is empty or holds `:` or a line break, or whose value is `null`, an object or text with a line break, SHALL be left out. When the server refuses the request or does not answer, the promise SHALL settle with `null`. A published site's host SHALL NOT provide `createPage`.

#### Scenario: A page that exists answers as it is

- **WHEN** the garden has `pages/Project Alpha.md` and a plugin calls `host.createPage("project alpha", { status: "new" })`
- **THEN** the answer is the page `project alpha` with its file, the file is unchanged, and no editor opens anything

#### Scenario: An alias answers with the alias's page

- **WHEN** `pages/Apple.md` has `alias:: Pomme` and a plugin calls `host.createPage("Pomme")`
- **THEN** the answer is the page `pomme` with no file and `alias` naming `apple`, and no file is written

#### Scenario: A page with properties gets Logseq's file

- **WHEN** a plugin calls `host.createPage("Book", { author: "Ann", tags: ["Reading", "[[Fiction]]"] }, { redirect: false })`
- **THEN** `pages/Book.md` holds `author:: Ann`, `tags:: [[Reading]], [[Fiction]]`, an empty line and `-`, and the answer is the page `book` with those properties and that file

#### Scenario: No first block

- **WHEN** a plugin calls `host.createPage("Book", { author: "Ann" }, { redirect: false, createFirstBlock: false })`
- **THEN** `pages/Book.md` holds only `author:: Ann`

#### Scenario: A page without properties writes no file

- **WHEN** a plugin calls `host.createPage("Someday", {}, { redirect: false })` and no page has that name
- **THEN** no file is written, and the answer is the page `someday` with no file

#### Scenario: A namespaced page

- **WHEN** a plugin calls `host.createPage("Books/Dune", { author: "Herbert" }, { redirect: false })`
- **THEN** `pages/Books___Dune.md` holds the property, and no file is written for `Books`

#### Scenario: Redirect opens the page

- **WHEN** following is on and a plugin calls `host.createPage("Book", { author: "Ann" })`
- **THEN** the leading Neovim opens `pages/Book.md`, and the browser goes to the page `Book`

#### Scenario: An open buffer holds the path

- **WHEN** Neovim has an empty, unsaved buffer at `pages/Book.md` and a plugin calls `host.createPage("Book", { author: "Ann" })`
- **THEN** the answer is `null` and no file is written

#### Scenario: Another format

- **WHEN** a plugin calls `host.createPage("Book", { author: "Ann" }, { format: "org" })`
- **THEN** the answer is `null` and no file is written
