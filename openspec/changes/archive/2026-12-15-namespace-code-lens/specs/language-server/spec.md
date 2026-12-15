## ADDED Requirements

### Requirement: Count the pages under a namespace in a code lens

The server SHALL offer `textDocument/codeLens`. For a page that has rows in the Hierarchy its hover shows, it SHALL answer with one lens at the start of the first line, titled with the number of those rows, `page` or `pages`, `under` and the page's name, whose command is `lsg.namespacePages` with the page's URI as its argument. For a journal, a document with no title, or a page with no rows, it SHALL answer with no lens. The rows SHALL follow `:lsg/hierarchy-rows` as the hover does.

#### Scenario: A namespace page

- **WHEN** a client asks for the code lenses of `pages/Fruit.md` and the garden has `Fruit/Apple`, `Fruit/Apple/Red Delicious`, `Fruit/Pear` and a link to `Fruit/Quince`
- **THEN** the answer is one lens at 0:0 titled `4 pages under Fruit` that runs `lsg.namespacePages`

#### Scenario: A page with nothing under it

- **WHEN** a client asks for the code lenses of `pages/Fruit___Pear.md`
- **THEN** the answer is empty

### Requirement: List the pages under a namespace with a command

The server SHALL list `lsg.namespacePages` among its commands. Run with a page's URI, it SHALL answer with each page under that page, in the order of the Hierarchy, as an object with the page's `name`, the `uri` of its file or of the file Logseq would create for it, a `range` at the start of that file, and `exists`, which tells whether the file exists. For an unknown page or a page with nothing under it, it SHALL answer with an empty list.

#### Scenario: A linked page with no file

- **WHEN** a client runs `lsg.namespacePages` on `pages/Fruit.md` and only a link names `Fruit/Quince`
- **THEN** the answer includes `Fruit/Quince` with the URI of `pages/Fruit___Quince.md` and `exists` false

### Requirement: Pick a page under a namespace in Neovim

The Neovim guide SHALL give a client handler for `lsg.namespacePages` and a `:LsgPages` command that offer the pages under the page in the buffer with `vim.ui.select` and open the one picked, and `mise run lsp:nvim-check` SHALL check them on the fixture garden.

#### Scenario: Pick Fruit/Pear

- **WHEN** `:LsgPages` runs in `pages/Fruit.md` of the fixture garden and `Fruit/Pear` is picked
- **THEN** it offered `Fruit/Apple`, `Fruit/Pear` and `Fruit/Quince (no file)`, and `pages/Fruit___Pear.md` is open

### Requirement: Check the namespace code lens in the namespace journey

The namespace journey of `mise run lsp:journeys` SHALL, for each sampled namespace with a file, go to the definition of its link, ask for the code lenses of that page, and check that the first is titled with the number of rows its hover's Hierarchy lists, counting under `:lsg/hierarchy-rows :with-files` only the rows that have a file or are an alias.

#### Scenario: A namespace with a namespaced alias under it

- **WHEN** the garden's `pages/gh-dash.md` declares `alias:: [[GitHub/CLI/Extension/gh-dash]]` and the journey samples `GitHub/CLI/Extension`
- **THEN** the expected count includes that alias, and the step passes
