## ADDED Requirements

### Requirement: `lsg.namespaceFiles` lists the files of a page and every page under it

The server SHALL list `lsg.namespaceFiles` among its commands. A client runs the command with either a page `name` or a `textDocument`. The answer's `name` SHALL be the page's title, or the name as the client wrote it when no file holds the page. The answer's `files` SHALL be the URIs of the files to search: the page's own file when it has one, then the file of each page under it at any depth, in the order of the Hierarchy, each file once. The pages under a page SHALL be the pages the hover's Hierarchy lists when `:lsg/hierarchy-rows` is `:logseq`. The command SHALL use that list whatever the garden sets `:lsg/hierarchy-rows` to: the setting's other value, `:with-files`, only hides pages that have no file, and the search reads only files. The name SHALL match without regard to letter case, and an alias SHALL answer for the page it names, with that page's title and the pages under that title. With `up`, a whole number, the command SHALL answer for the namespace that many levels above the page, dropping that many parts from the end of the page's title and keeping at least the first part. A journal, a document with no title, or a missing argument SHALL get null. Logseq 0.10.15 cannot limit its search to a namespace: its search filters are commands, pages, whiteboards, blocks, files, recents and the current page ([`cmdk.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs)). The pages the command counts as a namespace's are the ones Logseq's Hierarchy section shows ([`hierarchy.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/hierarchy.cljs)).

`lsg.namespaceFiles` SHALL handle each kind of page Logseq knows as follows. A page with a file adds its file. A page that only links, tags or a property value name has no file, so it adds none, and its own children with files are still found. A namespace parent with no file can be named, and answers with the files under it. A page whose file name differs from its title, through `title::` or `:file/name-format`, adds the file the index holds for it. A journal has no namespace and gets null. A page hidden by `:hidden` in `logseq/config.edn` is outside the index and adds nothing, as Logseq leaves it out of the graph; a page with `public:: false` is shown in Logseq's app and adds its file. The pages Logseq makes for property keys and the built-in pages, such as `TODO` and `Contents`, have no `/` in their names, so they sit under no namespace.

#### Scenario: A page and the pages under it

- **WHEN** a client runs `lsg.namespaceFiles` with the text document `pages/Fruit.md`, and the garden holds `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`
- **THEN** the answer's `name` is `Fruit` and its `files` are the URIs of `pages/Fruit.md`, `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`, in that order

#### Scenario: A namespace parent with no file

- **WHEN** a client runs `lsg.namespaceFiles` with `{ "name": "fruit/citrus" }`, no file holds `Fruit/Citrus`, and `pages/Fruit___Citrus___Lemon.md` exists while only a link names `Fruit/Citrus/Lime`
- **THEN** the answer's `files` are the URI of `pages/Fruit___Citrus___Lemon.md` alone

#### Scenario: A file name that differs from the title

- **WHEN** `pages/lemon-notes.md` holds `title:: Fruit/Citrus/Lemon Notes` and a client runs `lsg.namespaceFiles` with `{ "name": "Fruit/Citrus" }`
- **THEN** the answer's `files` hold the URI of `pages/lemon-notes.md`

#### Scenario: An alias

- **WHEN** `pages/Fruit.md` holds `alias:: Obst` and a client runs `lsg.namespaceFiles` with `{ "name": "Obst" }`
- **THEN** the answer's `name` is `Fruit` and its `files` start with the URI of `pages/Fruit.md`, followed by the files under `Fruit`

#### Scenario: A page whose alias is namespaced

- **WHEN** `pages/Granny.md` holds `alias:: Fruit/Apple/Granny Smith` and a client runs `lsg.namespaceFiles` with `{ "name": "Fruit/Apple" }`
- **THEN** the answer's `files` hold the URI of `pages/Granny.md`, as Logseq's Hierarchy lists the page under its alias

#### Scenario: A level up

- **WHEN** a client runs `lsg.namespaceFiles` with the text document `pages/Fruit___Apple___Fuji.md` and `up` 1
- **THEN** the answer's `name` is `Fruit/Apple` and its `files` are the URIs of `pages/Fruit___Apple.md` and `pages/Fruit___Apple___Fuji.md`

#### Scenario: A journal

- **WHEN** a client runs `lsg.namespaceFiles` with a journal's text document
- **THEN** the answer is null
