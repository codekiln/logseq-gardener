# live-page-preview Specification

## Purpose

Preview a garden's pages in a browser as `lsg publish` renders them, from the current worktree, with `lsg preview` and the Neovim plugin's `:Lsg preview`, rendering a page only when it is asked for and reloading it after a change.
## Requirements
### Requirement: Serve a garden's pages as publishing renders them

`lsg preview [--graph PATH] [--port N]` SHALL serve one garden on `127.0.0.1`. The garden SHALL be the folder `PATH`, or, without `--graph`, the nearest folder at or above the working directory that holds `logseq/config.edn`. The server SHALL listen on port `N`; with `--port 0`, the default, the operating system picks a free port. Once it listens, `lsg preview` SHALL print its address, such as `http://127.0.0.1:40123/`, as the first line on stdout. It SHALL prepare the garden as `lsg publish --include-all --journals --readable-urls --search` does with the garden's `:file/name-format`. For the route of a page, `GET /ROUTE` SHALL answer with the HTML `lsg publish` writes for that route, plus a script that reloads the page after a change. It SHALL serve each script, stylesheet, reference fragment, data file and asset such a page loads with the content `lsg publish` writes for it, and SHALL write no file other than the graph layout cache that the requirement `Keep the graph view's layout between preparations` describes.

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

### Requirement: Open the page of a file

`GET /_lsg/open?file=PATH` SHALL answer with a `302` redirect to the route of the page published from `PATH`, which is absolute or relative to the garden root. When no page is published from `PATH`, it SHALL answer `404` with a page that names the file and the reason the preparation gave, or says that the file is not a page of the garden.

#### Scenario: An absolute path

- **WHEN** a client requests `/_lsg/open?file=` followed by the absolute path of `pages/Fruit___Apple.md`
- **THEN** the answer redirects to `/Fruit/Apple/`

#### Scenario: A path relative to the garden

- **WHEN** a client requests `/_lsg/open?file=pages/Pear.md`
- **THEN** the answer redirects to `/Pear/`

#### Scenario: A file that is no page

- **WHEN** a client requests `/_lsg/open?file=README.md` in a garden with no `README.md`
- **THEN** the answer is `404` with a page that names `README.md`

### Requirement: Show every page to the person who runs the preview

The preview SHALL show a page that `public:: false`, the private-property check or the garden's all-pages-public rule would withhold from `lsg publish`, as if it were marked `public:: true`, because only the person who runs the preview sees it. `lsg publish` SHALL keep withholding those pages.

#### Scenario: A page marked public:: false

- **WHEN** a garden holds `pages/Secret.md` with `public:: false`, and a client opens it through `/_lsg/open`
- **THEN** the answer is the page `/Secret/` with its blocks

### Requirement: Render a page once, when it is asked for

The preview SHALL read and index the garden once per preparation, render a page the first time a client asks for it, and answer later requests for that route from memory until the garden is prepared again. It SHALL report on stderr how long each preparation took, by phase. While the graph view's layout or a page's graph data is still being computed, only the requests for those files SHALL wait for it; the preview SHALL answer every other request meanwhile, and SHALL compute each graph file at most once per preparation.

#### Scenario: A second page

- **WHEN** a client has opened one page of a prepared garden and then opens another
- **THEN** the second page is rendered without reading the garden again

#### Scenario: A page while the graph is laid out

- **WHEN** a client has asked for `/_graph/default.bin` and the layout has not finished, and a client then asks for a page's route
- **THEN** the page is answered before the layout finishes, and `/_graph/default.bin` is answered once the layout is done

#### Scenario: Two requests for the layout

- **WHEN** two clients ask for `/_graph/default.bin` before the layout has finished
- **THEN** both receive the same bytes, and the layout ran once

### Requirement: Follow changes on disk

The preview SHALL watch `pages/`, `journals/` and `assets/` and their subfolders and `logseq/config.edn`, and the garden root and each other folder that holds a Markdown file `garden::outside_note_files` lists, without their subfolders, ignoring hidden files and folders and Logseq's `bak` folder. It SHALL also read its standard input, one path per line, absolute or relative to the garden root, and treat each line as a change to that file.

After a change, once no further change has come for 150 ms, the preview SHALL render each changed Markdown file that is a page of the newest finished preparation from the file's new text with `PreviewSite::render_text`, and when every changed file renders, it SHALL serve those pages in place of the prepared ones until a preparation that read the new text finishes. A save that an editor names on standard input SHALL be rendered at once, without the 150 ms wait, when the path is in a folder the preview watches; any other path SHALL be ignored. A file with the same text it had at its last reported change SHALL count as no change, so a save the editor and the watcher both report renders and prepares once. Whether or not that render succeeds, it SHALL then prepare the garden again on another thread, and SHALL answer every request from the newest finished preparation until the new one finishes; it SHALL then empty its cache, count a new revision and answer from the new preparation. A change that comes while a preparation runs SHALL be rendered against the newest finished preparation in the same way, and SHALL start one more preparation once the running one finishes. `GET /_lsg/revision` SHALL answer the number of preparations.

Each HTML page the preview serves SHALL carry a tag that names its bytes. `GET /_lsg/revision?route=ROUTE&seen=TAG` SHALL answer the tag of the bytes the preview now serves at ROUTE, or `-` when it serves none, as soon as that differs from TAG, and otherwise once 25 seconds have passed. A served page's reload script SHALL wait on that request and reload the page when the answer differs from the page's own tag, so a page reloads when its own bytes change and not when another page's do.

This requirement decides when a page is served again, not which pages the preview serves, so the page cases in Logseq parity do not apply.

#### Scenario: A change to the open page

- **WHEN** a client has opened `/Pear/`, and another program writes `- A ripe pear.` to `pages/Pear.md`
- **THEN** `/_lsg/revision` changes, and `/Pear/` then shows `A ripe pear.`

#### Scenario: A change the prepared site renders alone

- **WHEN** a client has opened `/Pear/`, and another program adds a block of plain text to `pages/Pear.md`
- **THEN** stderr says the preview rendered `pages/Pear.md` from its new text, and `/Pear/` shows the block before the next preparation finishes

#### Scenario: The page after the background preparation

- **WHEN** a change to `pages/Pear.md` was rendered from its new text, and the background preparation then finishes
- **THEN** `/Pear/` answers the bytes `lsg publish` writes for the changed file, and its tag is the tag it had after the fast render

#### Scenario: The reload request answers a changed page

- **WHEN** a client waits on `/_lsg/revision?route=Pear/&seen=TAG` with the tag of the `/Pear/` it was served, and another program then changes `pages/Pear.md`
- **THEN** the request answers a tag other than TAG

#### Scenario: A change to another page leaves the page's tag alone

- **WHEN** a client has opened `/Pear/`, and another program changes `pages/Plum.md`, which neither links to nor is linked from `Pear`
- **THEN** the tag `/_lsg/revision?route=Pear/` answers after the next preparation is the tag `/Pear/` had before

#### Scenario: A path on standard input

- **WHEN** a client has opened `/Pear/`, `pages/Pear.md` changes, and its path is written to the preview's standard input
- **THEN** `/Pear/` shows the change without waiting for the watcher

#### Scenario: A change to a README at the root

- **WHEN** the garden holds `README.md` at its root, and another program changes it
- **THEN** `/_lsg/revision` changes

### Requirement: Leave out pages that share a title, and serve the rest

When two files in `pages/` or `journals/` have the same page title, such as two pages that both set `title:: Shared`, the preview SHALL leave out every page with that title and the pages under it, print the title on stderr, and serve every other page of the garden. Files outside `pages/` and `journals/` that share a title SHALL follow the markdown-garden-loading rule: the preview SHALL serve the page Logseq keeps.

#### Scenario: Two pages titled Shared

- **WHEN** a garden holds `pages/One.md` and `pages/Two.md`, each with `title:: Shared`
- **THEN** `lsg preview` serves the garden's other pages and stderr names `Shared`

### Requirement: Open the current page from Neovim

`:Lsg preview` SHALL start `lsg preview --graph ROOT` for the current buffer's Logseq graph root, with the plugin's `cmd` option's program, the first time it runs for that graph in this Neovim, and SHALL open `ADDRESS_lsg/open?file=FILE` for the buffer's file with `vim.ui.open` once the server prints its address. Later runs for the same graph SHALL use the same server. While a server runs, Neovim SHALL write the full path of each buffer it writes inside that server's graph root, followed by a newline, to the server's standard input. Neovim SHALL stop every server it started when it exits. In a buffer outside a Logseq graph it SHALL warn and start nothing. When the buffer has unsaved changes it SHALL say that the preview shows the file on disk.

#### Scenario: Preview a page

- **WHEN** `:Lsg preview` runs in `pages/Recipes.md` of the fixture Logseq graph
- **THEN** `vim.ui.open` receives an address on `127.0.0.1` that ends in the file's path, and that address leads to `/Recipes/`, which holds `<h1>Recipes</h1>`

#### Scenario: Write a previewed page

- **WHEN** a preview server runs for the fixture Logseq graph, and `:write` runs in `pages/Recipes.md`
- **THEN** the server's standard input receives the full path of `pages/Recipes.md` and a newline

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

### Requirement: Keep the graph view's layout between preparations

The preview SHALL keep each graph layout it computes in the folder `lsg/graph-layout` under the user's cache directory: `$XDG_CACHE_HOME` when it is set to an absolute path, otherwise `~/.cache`, and on Windows `%LOCALAPPDATA%`. When the garden's nodes, links and forces match a kept layout, the preview SHALL reuse it instead of laying the graph out, after a change to the garden and after `lsg preview` starts again. A reused layout SHALL give the same `/_graph/default.bin` and `/_graph/journals.bin` bytes as a fresh one. The folder SHALL keep only the most recently used layouts, at most 16 files. When no cache directory can be found or written, the preview SHALL lay the graph out as before and still serve it. The preview SHALL write nothing inside the garden. This requirement decides no page of the garden, so the Logseq parity page cases do not apply.

#### Scenario: Opening the graph again after an edit that changes no link

- **WHEN** a client has opened `/_graph/default.bin`, another program changes the text of a block in `pages/Pear.md` without changing a link, and once the garden is prepared again a client opens `/_graph/default.bin`
- **THEN** the preview reads the kept layout instead of laying the graph out, and the answer has the same bytes as the first

#### Scenario: Opening the graph after the preview starts again

- **WHEN** `lsg preview` has served `/_graph/default.bin`, stops, starts again on the same garden, and a client opens `/_graph/default.bin`
- **THEN** the preview reads the kept layout instead of laying the graph out, and the answer has the same bytes as before it stopped

#### Scenario: An edit that adds a link

- **WHEN** another program adds `[[Quince]]` to `pages/Pear.md` and a client then opens `/_graph/default.bin`
- **THEN** the preview lays the graph out again and keeps the new layout beside the old one

#### Scenario: No cache directory

- **WHEN** neither `XDG_CACHE_HOME`, `HOME` nor `LOCALAPPDATA` names a folder the preview can write, and a client opens `/_graph/default.bin`
- **THEN** the answer is `200` with the layout computed for this request

### Requirement: Share one preview server for each garden

On Linux and macOS, `lsg preview` without `--alone` and with `--port 0` SHALL use one shared server for each garden root and each `lsg` executable. It SHALL connect to the Unix socket `lsg-<version>-<key>.preview` in `$XDG_RUNTIME_DIR/lsg/`, or, when `XDG_RUNTIME_DIR` is unset or empty, in `lsg-<uid>/` in the system's temporary folder, created with mode `0700`. `<key>` SHALL be the 16-hexadecimal-digit FNV-1a hash that the shared `lsg lsp` uses for the same garden root and executable, both with symbolic links resolved. It SHALL send one line naming the root and the executable, and the server SHALL answer `ok ADDRESS` when it serves that root for that executable, and `other` otherwise.

When no server answers, `lsg preview` SHALL take an exclusive lock on `lsg-<version>-<key>.preview.lock`, look again, remove a socket file no server answers on, and start the server in a new session with its own executable, waiting up to 10 seconds for it to listen. When the server cannot start, or answers `other`, `lsg preview` SHALL say why on stderr and serve the garden alone in its own process.

Once connected, `lsg preview` SHALL print the server's address as its first line on stdout, send each line it reads on standard input to the server, and print each line the server sends on stderr. The server SHALL treat a line from any session as a file an editor saved, and SHALL send every message it prints to every session. When the server closes the session, `lsg preview` SHALL exit with status 1. When its standard input ends and is not a terminal, `lsg preview` SHALL end its session and exit with status 0.

This requirement decides how a preview is shared, not which pages it serves, so the page cases of Logseq parity behave as the requirement `Serve a garden's pages as publishing renders them` says.

#### Scenario: Two editors preview one garden

- **WHEN** two `lsg preview --graph ROOT` processes run for one fixture garden with one runtime folder
- **THEN** both print the same address, the runtime folder holds one `.preview` socket, and that address serves a page that each one opens

#### Scenario: A save from one editor reloads the other's page

- **WHEN** two `lsg preview` processes share a server, and the second one's standard input names a page file that changed on disk
- **THEN** the page the first one opened serves the new text

#### Scenario: An editor that crashed

- **WHEN** the process that started `lsg preview` closes its standard input without stopping it
- **THEN** `lsg preview` exits with status 0, and the shared server exits once its wait ends

#### Scenario: A worktree has its own preview

- **WHEN** `lsg preview` runs for a garden and for another folder holding the same files
- **THEN** each prints its own address, and the runtime folder holds two `.preview` sockets

#### Scenario: A socket left by a crashed server

- **WHEN** the runtime folder holds the garden's `.preview` socket file and no server listens on it
- **THEN** `lsg preview` removes it, starts a server and prints its address

### Requirement: Stop the shared preview after its last editor leaves

The shared preview server SHALL exit 60 seconds after its last session ends, or after the number of seconds `LSG_PREVIEW_IDLE_EXIT_SECONDS` names, unless a session connects meanwhile, and SHALL remove its socket when it exits. A browser's requests SHALL NOT keep the server running. When the server's socket file is removed or replaced by another server's, the server SHALL accept no more sessions and SHALL exit once its sessions end.

#### Scenario: The last editor leaves

- **WHEN** `LSG_PREVIEW_IDLE_EXIT_SECONDS` is `1` and the only `lsg preview` of a shared server is stopped
- **THEN** within a few seconds the server's address no longer answers and its socket is gone

#### Scenario: An editor returns within the wait

- **WHEN** the only `lsg preview` of a shared server stops, and another starts for the same garden before the wait ends
- **THEN** the new one prints the same address

### Requirement: Serve one editor alone

`lsg preview --alone`, `lsg preview --port N` with `N` other than 0, and `lsg preview` on Windows SHALL serve the garden in their own process, use no socket, and stop when they are stopped, as the requirement `Serve a garden's pages as publishing renders them` describes.

#### Scenario: Preview alone

- **WHEN** `lsg preview --alone --graph ROOT` runs
- **THEN** it prints an address that serves the garden's pages, and the runtime folder holds no `.preview` socket
