## ADDED Requirements

### Requirement: Opening a page from a plugin

In the live web view, the host SHALL provide `host.openPage(name, { anchor, replace })`, which goes to the page `name` finds, as Logseq 0.10.15's `logseq.App.pushState('page', { name }, { anchor })` runs `redirect-to-page!` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L460-L478)), and returns a promise. `lsg lsp` SHALL find the page as `host.getPage` finds it and answer with the page's address in the live view. The browser SHALL then go there as a click on a link to the page goes: it SHALL tell `lsg lsp`, which opens the page in Neovim while Neovim's following switch is on, and load the address with a new history entry, or in place of the current one when `replace` is `true`, as Logseq's `replaceState` does. An `anchor` of the form `ls-block-<uuid>` SHALL become the fragment `#block-<uuid>`, which marks the block with that `id::`; any other anchor SHALL become the fragment as it is. When the address is the page shown, the browser SHALL stay, and go to the anchor's fragment when there is one. The promise SHALL settle with `true` when the browser goes or stays on the page, and with `false` otherwise.

The host SHALL also provide `host.pushState(route, params, query)` and `host.replaceState(route, params, query)` with Logseq's arguments: for the route `page` they SHALL call `host.openPage(params.name, { anchor: query?.anchor, replace })`. Any other route, and a `page` route with no name, SHALL log a warning under the plugin's id, go nowhere and settle with `false`.

A name that is not a string or is empty, a name that finds no page, and a page the live view draws no address for SHALL log a warning under the plugin's id that names the page, go nowhere and settle with `false`.

A published site's host SHALL NOT provide `openPage`, `pushState` or `replaceState`.

The page cases of Logseq parity, with where each name goes:

- a page with a file, and a name in a different letter case from the page's title, go to that page;
- a page only a link, a tag or a property value names, and a namespace parent with no file, go to the page the live view draws for the name;
- an alias goes to the page that lists it, as a link to the alias does in the live view, since the live view draws no page for an alias;
- a journal with a file goes to it, and a journal title in the garden's format with no file goes to an empty journal page, as Logseq shows one;
- a page hidden by `public:: false` is opened like any other, since `public::` only keeps it out of a published site; a page hidden by `:hidden` finds no page, as `host.getPage` finds none;
- a property key's page and a page Logseq creates in every graph, such as `TODO`, go to the page the live view draws for the name, and warn when the live view draws none;
- a name no page has warns and goes nowhere, where Logseq shows an empty page; [Issue #2559](https://github.com/codekiln/logseq-gardener/issues/2559) tracks drawing it.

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

#### Scenario: A name the view can't open

- **WHEN** a plugin calls `host.openPage` with a name no page has, or `host.pushState("all-pages")`
- **THEN** the browser stays, the console shows a warning that names the plugin, and the promise settles with `false`

### Requirement: Opening a page or block in the sidebar from a plugin

In the live web view, the host SHALL provide `host.openInSidebar(target)`, which opens a page or a block in the right sidebar, as Logseq 0.10.15's `logseq.Editor.openInRightSidebar` runs `open-block-in-sidebar!` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L581-L586)), and returns a promise. Logseq names a page by its uuid; `lsg` gives pages no uuids, so a page SHALL be named by its name. `target` SHALL be:

- a string in uuid form, or a block name with a `uuid`, naming the block with that `id::` on any page: `lsg lsp` SHALL answer with the address of the page that holds it, and the sidebar SHALL show the block as a Shift-click on a link to it shows it;
- a block name with only a `line` and `version`, naming a block of the page shown: the host SHALL Shift-click the block's bullet, as the block menu's Open in sidebar does;
- any other string, naming a page as `host.openPage` finds it: the sidebar SHALL show the page as a Shift-click on a link to it shows it.

The sidebar SHALL open with the new card first, and the person SHALL stay where they were in the main view. The promise SHALL settle with `true` when the sidebar shows the card, and with `false` otherwise. A target that finds no page or block SHALL log a warning under the plugin's id and open nothing. On a window too narrow for the sidebar the call SHALL open nothing, as Shift-click opens nothing there. The site's sidebar script SHALL take the requests `{ type: 'page', route }` and `{ type: 'block', route, block }` from a script, and the site's shell SHALL pass such a request on, loading the sidebar script on first use.

The page cases of Logseq parity are those of `host.openPage`: a page name finds the page `host.openPage` would go to, and warns where `host.openPage` warns.

#### Scenario: Open a page in the sidebar

- **WHEN** the view shows `Fruit` and a plugin calls `host.openInSidebar("apple")`
- **THEN** the sidebar opens with a card for `Apple`, the view still shows `Fruit`, and the promise settles with `true`

#### Scenario: Open a block of another page in the sidebar

- **WHEN** a block of `Apple` has `id:: <uuid>`, the view shows `Fruit`, and a plugin calls `host.openInSidebar("<uuid>")`
- **THEN** the sidebar opens with a card for that block

#### Scenario: Open a block of the page shown in the sidebar

- **WHEN** a plugin calls `host.openInSidebar(await host.currentBlock())` for a block with no `id::`
- **THEN** the sidebar opens with a card for that block

#### Scenario: A target that finds nothing

- **WHEN** a plugin calls `host.openInSidebar` with a uuid no block has
- **THEN** the sidebar doesn't change, the console shows a warning that names the plugin, and the promise settles with `false`
