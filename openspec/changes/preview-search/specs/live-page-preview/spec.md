## MODIFIED Requirements

### Requirement: Serve a garden's pages as publishing renders them

`lsg preview [--graph PATH] [--port N]` SHALL serve one garden on `127.0.0.1`. The garden SHALL be the folder `PATH`, or, without `--graph`, the nearest folder at or above the working directory that holds `logseq/config.edn`. The server SHALL listen on port `N`; with `--port 0`, the default, the operating system picks a free port. Once it listens, `lsg preview` SHALL print its address, such as `http://127.0.0.1:40123/`, as the first line on stdout. It SHALL prepare the garden as `lsg publish --include-all --journals --readable-urls --search` does with the garden's `:file/name-format`. For the route of a page, `GET /ROUTE` SHALL answer with the HTML `lsg publish` writes for that route, plus a script that reloads the page after a change. It SHALL serve each script, stylesheet, reference fragment, data file and asset such a page loads with the content `lsg publish` writes for it, and SHALL write no file.

`lsg preview` SHALL serve each page that `lsg publish --include-all --journals` would publish, which are the pages the Logseq 0.10.15 app shows (see the [local-static-publishing](https://github.com/codekiln/logseq-gardener/tree/main/openspec/specs/local-static-publishing), [published-namespace-hierarchy](https://github.com/codekiln/logseq-gardener/tree/main/openspec/specs/published-namespace-hierarchy) and [published-reference-only-pages](https://github.com/codekiln/logseq-gardener/tree/main/openspec/specs/published-reference-only-pages) specifications, and [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md) for the rule that a reference makes a page), and each page that publishing withholds, as the requirement `Show every page to the person who runs the preview` says. For the cases Logseq parity names:

- a page with a file, a journal with a file, and a page whose name is written in a different letter case from its title are served at their route;
- a page that only links, tags or a property value name is served at the route publishing gives it, with its title and the sections that list the blocks naming it;
- a journal without a file is served the same way, and the journals feed lists it;
- a namespace parent with no file is served at its route with the notice that it has no file and its Hierarchy section;
- the pages Logseq makes for property keys and the pages it creates in every graph, such as `TODO`, and `Contents` when `Contents` has no file, are served where publishing writes a page for them, as the published-reference-only-pages specification decides;
- an alias leads to its page's route, as it does in a published page's links, and has no route of its own;
- a page hidden by `:hidden` in `logseq/config.edn` is not read, as publishing does not read it.

It SHALL also serve the pages publishing writes that belong to no single page: All pages with its paging pages and list data, the journals feed with its earlier pages, the page at `/`, and the graph view with its data files and each page's graph data. It SHALL serve search, as the requirement `Search the garden from a previewed page` says, and SHALL leave out the offline service worker, plugin modules, the flashcard widget and redirects from old addresses.

#### Scenario: The page matches the published page

- **WHEN** `lsg preview` serves a garden whose `logseq/config.edn` sets `:publishing/all-pages-public? true`, and a client requests the route of `pages/Fruit___Apple.md`
- **THEN** the answer, less the reload script, is the file `Fruit/Apple/index.html` that `lsg publish --include-all --journals --readable-urls --search` writes for the same garden

#### Scenario: The files the page loads

- **WHEN** a client requests each script, stylesheet, reference fragment and asset the page names
- **THEN** each answer is `200` with the bytes `lsg publish` writes for that route

#### Scenario: A namespace parent with no file

- **WHEN** the garden holds `pages/Fruit___Apple.md` and no file for `Fruit`, and a client requests `/Fruit/`
- **THEN** the answer, less the reload script, is the file `Fruit/index.html` that `lsg publish` writes

#### Scenario: A page that only a link names

- **WHEN** a block holds `[[Orchard]]`, no file has that title, and a client requests `/Orchard/`
- **THEN** the answer, less the reload script, is the file `Orchard/index.html` that `lsg publish` writes, which lists the block under Linked References

#### Scenario: A page that only a tag or a property value names

- **WHEN** a block holds `#harvest`, a page's `season::` property holds `[[Autumn]]`, no file has either title, and a client requests each page's route
- **THEN** each answer, less the reload script, is the file `lsg publish` writes for that route

#### Scenario: A journal without a file

- **WHEN** a block links to the journal of 19 December 2026, `journals/2026_12_19.md` does not exist, and a client requests that journal's route
- **THEN** the answer, less the reload script, is the file `lsg publish` writes for that route

#### Scenario: Every link on a served page leads to a page

- **WHEN** a client requests each address that a served page, All pages, the journals feed or the graph view links to inside the preview
- **THEN** each answer is `200`

#### Scenario: All pages, the journals feed and the graph view

- **WHEN** a client requests `/`, `/pages.html`, `/_pages/list.json`, `/graph.html` and `/_graph/default.bin`
- **THEN** each answer, less the reload script of an HTML page, is the file `lsg publish` writes for that route

#### Scenario: A route with no page

- **WHEN** a client requests `/No/Such/Page/`
- **THEN** the answer is `404` with a page that says the garden has no page at that address

## ADDED Requirements

### Requirement: Search the garden from a previewed page

Every HTML page `lsg preview` serves, other than reference and graph fragments, SHALL load the search that `lsg publish --search` adds to a page: the search button in the header and the Cmd/Ctrl+K dialog that [accessible-static-search](https://github.com/codekiln/logseq-gardener/tree/main/openspec/specs/accessible-static-search) describes, reading the files [static-search-contract](https://github.com/codekiln/logseq-gardener/tree/main/openspec/specs/static-search-contract) describes. The preview SHALL build the search files on a thread of their own the first time a client requests one of them after a preparation, SHALL answer other requests while they are built, and SHALL keep them until the garden is prepared again. A garden that no client searches SHALL cost only the search records each preparation builds.

The search SHALL find the pages and blocks `lsg publish --search` finds for the same garden, and each page that publishing withholds and the preview shows, as the requirement `Show every page to the person who runs the preview` says. Each block result SHALL lead to an anchor on its page. The cases Logseq parity names follow from the pages the preview serves and from the [garden-search-index](https://github.com/codekiln/logseq-gardener/tree/main/openspec/specs/garden-search-index) specification: a page with a file, a journal with a file and a page that only links, tags or a property value name are found by title; an alias is found as its page; a journal without a file is found by title when a reference names it; a page hidden by `:hidden` is not read.

#### Scenario: The search files match the published files

- **WHEN** `lsg preview` serves a garden that withholds no page, and a client requests each search file `lsg publish --include-all --journals --readable-urls --search` writes for the same garden
- **THEN** each answer is `200` with the bytes `lsg publish` writes for that route

#### Scenario: A page loads search

- **WHEN** a client requests the route of a page
- **THEN** the page's head names the search manifest, the search styles and the search start-up script

#### Scenario: A block result leads to its block

- **WHEN** a client picks a block result in the search dialog
- **THEN** the browser opens the block's page, and the page holds the anchor the result names

#### Scenario: A withheld page is found

- **WHEN** a page holds `public:: false` and a client searches for its title in the preview
- **THEN** the dialog lists the page

#### Scenario: Other pages answer while the search files are built

- **WHEN** a client requests the search manifest for the first time after a preparation, and another client requests a page meanwhile
- **THEN** the page answers without waiting for the search files
