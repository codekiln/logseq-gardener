## MODIFIED Requirements

### Requirement: Opening a page from a plugin

In the live web view, the host SHALL provide `host.openPage(name, { anchor, replace })`, which goes to the page `name` finds, as Logseq 0.10.15's `logseq.App.pushState('page', { name }, { anchor })` runs `redirect-to-page!` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L460-L478)), and returns a promise. `lsg lsp` SHALL find the page as `host.getPage` finds it and answer with the page's address in the live view. The browser SHALL then go there as a click on a link to the page goes: it SHALL tell `lsg lsp`, which opens the page in Neovim while Neovim's following switch is on, and load the address with a new history entry, or in place of the current one when `replace` is `true`, as Logseq's `replaceState` does. An `anchor` of the form `ls-block-<uuid>` SHALL become the fragment `#block-<uuid>`, which marks the block with that `id::`; any other anchor SHALL become the fragment as it is. When the address is the page shown, the browser SHALL stay, and go to the anchor's fragment when there is one. The promise SHALL settle with `true` when the browser goes or stays on the page, and with `false` otherwise.

The host SHALL also provide `host.pushState(route, params, query)` and `host.replaceState(route, params, query)` with Logseq's arguments: for the route `page` they SHALL call `host.openPage(params.name, { anchor: query?.anchor, replace })`. Any other route, and a `page` route with no name, SHALL log a warning under the plugin's id, go nowhere and settle with `false`.

A name that no page has SHALL go to an empty page titled as given, as Logseq's page view adds such a page and shows it with one empty block, at the address the page's file will have once saved, as the requirement `An empty page for a name no page has` of `live-web-view` says; Neovim SHALL open that file, unwritten, while following is on. A name whose file already exists at the path a link to the name opens, but that finds no page, SHALL find no page, so an empty page never stands in for a file.

A name that is not a string or is empty, and a page the live view draws no address for SHALL log a warning under the plugin's id that names the page, go nowhere and settle with `false`.

A published site's host SHALL NOT provide `openPage`, `pushState` or `replaceState`.

The page cases of Logseq parity, with where each name goes:

- a page with a file, and a name in a different letter case from the page's title, go to that page;
- a page only a link, a tag or a property value names, and a namespace parent with no file, go to the page the live view draws for the name;
- an alias goes to the page that lists it, as a link to the alias does in the live view, since the live view draws no page for an alias;
- a journal with a file goes to it, and a journal title in the garden's format with no file goes to an empty journal page, as Logseq shows one;
- a page hidden by `public:: false` is opened like any other, since `public::` only keeps it out of a published site; a page hidden by `:hidden` is no page Logseq knows, so its name goes to an empty page, as a name no page has does;
- a property key's page goes to the page the live view draws for the name, and a page Logseq creates in every graph, such as `TODO`, goes there when something names it, and otherwise to an empty page titled as Logseq spells it;
- a name no page has goes to an empty page titled as given.

#### Scenario: Open a page by its name

- **WHEN** the view shows `Fruit`, following is on, and a plugin calls `host.openPage("apple")` for the page `Apple`
- **THEN** the browser loads `Apple`, Neovim opens `pages/Apple.md`, the promise settles with `true`, and Back returns to `Fruit`

#### Scenario: Replace the history entry

- **WHEN** a plugin calls `host.replaceState("page", { name: "Apple" })` while the view shows `Fruit`
- **THEN** the browser loads `Apple`, and Back doesn't return to `Fruit`

#### Scenario: Open a page at a block

- **WHEN** a plugin calls `host.pushState("page", { name: "Apple" }, { anchor: "ls-block-<uuid>" })` for a block of `Apple` with that `id::`
- **THEN** the browser loads `Apple` at `#block-<uuid>`

#### Scenario: Open an alias

- **WHEN** `Apple` lists `alias:: Pomme`, and a plugin calls `host.openPage("pomme")`
- **THEN** the browser loads `Apple`

#### Scenario: Open a page only links name

- **WHEN** only `[[Orchard]]` in `Fruit` names `Orchard`, and a plugin calls `host.openPage("Orchard")`
- **THEN** the browser loads the page the live view draws for `Orchard`

#### Scenario: Open a journal with no file

- **WHEN** no file or link gives the journal of 2026-12-30 a page, and a plugin calls `host.openPage` with its title in the garden's format
- **THEN** the browser loads an empty journal page for that day

#### Scenario: Open a name no page has

- **WHEN** following is on and a plugin calls `host.openPage("Quince")`, a name no file, link, tag or property names
- **THEN** the browser loads an empty page titled `Quince` with one empty block, Neovim opens `pages/Quince.md` unwritten, and the promise settles with `true`

#### Scenario: A route the view can't open

- **WHEN** a plugin calls `host.pushState("all-pages")`
- **THEN** the browser stays, the console shows a warning that names the plugin, and the promise settles with `false`

### Requirement: Making a page from a plugin

In the live web view, the host SHALL provide `host.createPage(name, properties, options)`, as Logseq 0.10.15's `logseq.Editor.createPage` makes a page ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L555-L570), [page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L125-L175)). It SHALL return a promise of the page in the shape `host.getPage` returns, or `null`. When `host.getPage` would find a page for `name` as given, the call SHALL answer with that page and change nothing; this covers every page `host.getPage` finds, such as a page with a file, a page only a link, tag or property value names, an alias, a namespace parent, a journal with or without a file, today's journal, a property key's page and the pages Logseq makes in every graph, and it finds no page hidden by `:hidden`, as `host.getPage` doesn't. Otherwise Logseq cleans the title by trimming it and taking off `[[ ]]` around it, `#` before it and one slash at either end. When the cleaned title finds a page with a file, the call SHALL answer with that page and change nothing, and with `redirect` open it as below, as Logseq's `create!` changes only an empty page. Otherwise, when `properties` holds at least one property, `lsg lsp` SHALL write the file Logseq writes for the new page, at the path a link to the page opens: the property lines, in the order the plugin gave them, each key in lower case with spaces as `-` and a list value as its distinct items in `[[ ]]` joined with `, `, each line ending in a line break. Logseq adds no empty block after the properties, because the properties block already makes the page non-empty, so `options.createFirstBlock` and `options.journal` SHALL change nothing. A call without properties SHALL write no file, as Logseq writes none for a page whose only block is empty ([file.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/file.cljs#L45-L70)). A garden whose `:file/name-format` is `:legacy`, where Logseq also writes a `title::` property for some titles, SHALL get the same file as any other garden. The answer SHALL be the new page, with its file when one was written. Unless `options.redirect` is `false`, the Neovim that leads the view SHALL open the page's file while following is on, as a click on a link to it does, and the browser SHALL go to the page. A page without properties, whose file isn't written, SHALL show as an empty page, as the requirement `An empty page for a name no page has` of `live-web-view` says, so the browser goes there as Logseq goes to the new page. The call SHALL answer `null` and write nothing when the name is empty after cleaning, when `options.format` is given and is not `markdown`, when a file already exists at the path, or when a Neovim buffer holds the path. A property whose key is empty or holds `:` or a line break, or whose value is `null`, an object or text with a line break, SHALL be left out. When the server refuses the request or does not answer, the promise SHALL settle with `null`. A published site's host SHALL NOT provide `createPage`.

#### Scenario: A page that exists answers as it is

- **WHEN** the garden has `pages/Project Alpha.md` and a plugin calls `host.createPage("project alpha", { status: "new" })`
- **THEN** the answer is the page `project alpha` with its file, the file is unchanged, and no editor opens anything

#### Scenario: An alias answers with the alias's page

- **WHEN** `pages/Apple.md` has `alias:: Pomme` and a plugin calls `host.createPage("Pomme")`
- **THEN** the answer is the page `pomme` with no file and `alias` naming `apple`, and no file is written

#### Scenario: A page with properties gets Logseq's file

- **WHEN** a plugin calls `host.createPage("Book", { author: "Ann", tags: ["Reading", "[[Fiction]]"] }, { redirect: false })`
- **THEN** `pages/Book.md` holds the lines `author:: Ann` and `tags:: [[Reading]], [[Fiction]]`, in that order and nothing else, and the answer is the page `book` with those properties and that file

#### Scenario: Properties keep the plugin's order

- **WHEN** a plugin calls `host.createPage("Book", { year: 1965, author: "Ann" }, { redirect: false })`
- **THEN** `pages/Book.md` holds `year:: 1965` and then `author:: Ann`

#### Scenario: A cleaned name finds a page with a file

- **WHEN** the garden has `pages/Fruit.md` and a plugin calls `host.createPage("[[Fruit]]", { a: "b" }, { redirect: false })`
- **THEN** the answer is the page `fruit`, and the file is unchanged

#### Scenario: A page only a link names

- **WHEN** a block writes `[[Someday]]`, no file has that title, and a plugin calls `host.createPage("Someday", { a: "b" })`
- **THEN** the answer is the page `someday` with no file, and no file is written, as `getPage` finds the name as given

#### Scenario: A page without properties writes no file

- **WHEN** a plugin calls `host.createPage("Someday", {}, { redirect: false })` and no page has that name
- **THEN** no file is written, and the answer is the page `someday` with no file

#### Scenario: A namespaced page

- **WHEN** a plugin calls `host.createPage("Books/Dune", { author: "Herbert" }, { redirect: false })`
- **THEN** `pages/Books___Dune.md` holds the property, and no file is written for `Books`

#### Scenario: Redirect opens the page

- **WHEN** following is on and a plugin calls `host.createPage("Book", { author: "Ann" })`
- **THEN** the leading Neovim opens `pages/Book.md`, and the browser goes to the page `Book`

#### Scenario: Redirect opens a page without properties

- **WHEN** following is on and a plugin calls `host.createPage("Reading List")` with no properties, and no page has that name
- **THEN** no file is written, the leading Neovim opens `pages/Reading List.md`, and the browser goes to an empty page titled `Reading List`

#### Scenario: An open buffer holds the path

- **WHEN** Neovim has an empty, unsaved buffer at `pages/Book.md` and a plugin calls `host.createPage("Book", { author: "Ann" })`
- **THEN** the answer is `null` and no file is written

#### Scenario: Another format

- **WHEN** a plugin calls `host.createPage("Book", { author: "Ann" }, { format: "org" })`
- **THEN** the answer is `null` and no file is written
