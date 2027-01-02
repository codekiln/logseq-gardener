## Purpose

The person publishing a garden can add plugins that run in the reader's browser, such as a player that keeps a recording playing while the reader clicks from page to page. `lsg publish --plugin` checks each plugin's manifest before it writes any file. On the published site, a script fetches the page the reader clicks and swaps in its main content, so the plugin keeps running. Without `--plugin`, `lsg publish` adds nothing to the pages.
## Requirements
### Requirement: Plugin manifest

A plugin SHALL be described by a JSON manifest file with `id` (lower-case letters, digits and hyphens), `apiVersion` (the host API major version, currently `1`), `version` (the plugin's own version string), `module` (a path to an ES module relative to the manifest), optional `styles` (paths to CSS files relative to the manifest), `activation` (`after-load` or `on-demand`), optional `pageProperties` (names of page properties the plugin may read) and optional `build` (an object with `command`, a non-empty array of strings; optional `blocks`, a boolean; and optional `timeoutSeconds`, an integer from 1 to 600). `module` SHALL be required when `build` is absent and optional when it is present; `activation` SHALL be present exactly when `module` is; `styles` SHALL require `module`. The SDK SHALL parse and validate manifests through one operation shared by the CLI and other callers.

#### Scenario: Valid manifest accepted

- **WHEN** a caller publishes with a manifest whose fields are well formed and whose module and stylesheets are regular files inside the manifest's folder
- **THEN** publication succeeds and copies the module and stylesheets under `plugins/<id>/`

#### Scenario: Build-only manifest accepted

- **WHEN** a caller publishes with a manifest that has `build` and no `module`
- **THEN** publication runs the build command, copies no plugin files and adds no plugin entry to `lsg-site.json`

### Requirement: Plugin manifest validation before output

The publisher SHALL check every plugin manifest before creating the output directory. It SHALL reject, with an error naming the manifest path and the problem: an unsupported `apiVersion`, a malformed or duplicate `id`, a missing field, a manifest with neither `module` nor `build`, an unknown `activation`, a malformed `build` section, a module or stylesheet path that is absolute, contains `..`, passes through a symlink, or is not a regular file, a build command whose first element contains `/` and does not name a regular file inside the manifest's folder, and a copied path that collides with another generated file. Plugins SHALL be ordered by `id`, so output does not depend on argument order.

#### Scenario: Unsupported API version

- **WHEN** a manifest declares `apiVersion` `2`
- **THEN** publication fails before the output directory exists and the error names the manifest and the supported version

#### Scenario: Duplicate plugin id

- **WHEN** two manifests declare the same `id`
- **THEN** publication fails before the output directory exists and the error names both manifest paths

#### Scenario: Escaping asset path

- **WHEN** a manifest's `module` is `../player.js`
- **THEN** publication fails before the output directory exists and the error names the manifest and the path

#### Scenario: Empty manifest

- **WHEN** a manifest has neither `module` nor `build`
- **THEN** publication fails before the output directory exists and the error names the manifest

#### Scenario: Escaping build command

- **WHEN** a manifest's `build.command` is `["../tools/build.mjs"]`
- **THEN** publication fails before the output directory exists and the error names the manifest and the path

#### Scenario: Argument order

- **WHEN** the same plugins are passed in two different orders
- **THEN** both outputs are byte-identical

### Requirement: Per-page plugin metadata

With at least one plugin that has a `module`, each generated page SHALL include a `<script type="application/json" data-lsg-page>` element holding the page's `id`, `title`, `url`, the site `revision`, and a `plugins` object keyed by plugin id. A plugin's entry SHALL hold the values of the page properties named in its `pageProperties`, taken only from properties the page publishes visibly, and the values its build contributions add for that page; a page with none of those SHALL have no entry for that plugin. The site manifest's plugin list (`plugins` with `id`, `version`, `module`, `styles` and `activation`, using output-relative URLs) SHALL be added to `lsg-site.json` and SHALL list the plugins that have a `module`.

#### Scenario: Recording metadata

- **WHEN** a plugin names `recording` in `pageProperties` and a published page has `recording:: https://example.com/a.mp3`
- **THEN** that page's metadata holds `{"recording": "https://example.com/a.mp3"}` under the plugin's id, and a page without the property has no entry for the plugin

#### Scenario: Contributed metadata

- **WHEN** a plugin with a module contributes `{"chapters": […]}` for a page without any of its page properties
- **THEN** that page's metadata holds `{"chapters": […]}` under the plugin's id

#### Scenario: Hidden properties stay hidden

- **WHEN** a plugin names a property that the publisher hides from readers, or a page is withheld
- **THEN** no generated file contains that property's value or that page's metadata

### Requirement: No plugin cost without plugins

When neither `--plugin` nor the garden's `:lsg/plugins` key turns on a plugin with a `module`, generated pages SHALL contain no page metadata element and no reference to the host module, and SHALL make no request for plugin or host code.

#### Scenario: Plain publication

- **WHEN** a garden whose `logseq/config.edn` has no `:lsg/plugins` key is published without `--plugin`
- **THEN** every generated HTML file is identical to the same build before the plugin host existed, except that each `{{renderer …}}` macro is an empty `span.lsg-renderer`, and a reader's page load requests no host or plugin module

#### Scenario: Build-only plugins

- **WHEN** a garden is published with only build-only plugins
- **THEN** no page has a page metadata element or a host reference, and a reader's page load requests no host or plugin module

#### Scenario: First-party plugin turned on

- **WHEN** a garden turns on `sequence-header` with `:lsg/plugins` and is published without `--plugin`
- **THEN** every page except the graph view carries a page metadata element and loads the host module after first paint

### Requirement: Host loading and plugin activation

With at least one plugin that has a `module`, each page SHALL load the host module after first paint. The host SHALL import an `after-load` plugin on every page, and an `on-demand` plugin only on the first page whose metadata has an entry for it. Each plugin module SHALL be imported at most once per document, its stylesheets SHALL be added once, and its default export's `setup(host)` SHALL be called once, after the host checks that the export's `id` and `apiVersion` match its manifest.

#### Scenario: On-demand plugin

- **WHEN** a reader opens a page with no metadata for an `on-demand` plugin and then navigates to a page with metadata for it
- **THEN** the plugin module is requested only after the second navigation, once

#### Scenario: Mismatched export

- **WHEN** a plugin module exports an `id` different from its manifest
- **THEN** the host skips that plugin's `setup`, logs a diagnostic naming the plugin, and the page keeps working with ordinary links and native media

### Requirement: Same-document navigation

With at least one plugin, the host SHALL be the only navigation owner. On a plain left click of a same-site link to a published page, the host SHALL fetch the destination, check that its `revision` matches the current one, and then: abort the current page's signal and run its cleanups; replace `<main>`, the document title and the page metadata; push a history entry; run `lsg`'s registered page initializers on the new `<main>`; notify plugins; and finally reveal the URL fragment and move focus as on a full page load. Back and Forward SHALL follow the same steps. A response superseded by a newer navigation SHALL be dropped. A fetch failure SHALL fall back to an ordinary page load.

#### Scenario: Recording keeps playing

- **WHEN** a plugin's persistent region holds a playing `<audio>` element and the reader follows a page link, then presses Back
- **THEN** the same `<audio>` element keeps playing without restarting, and each page shows its own content

#### Scenario: Fragment after adoption

- **WHEN** the reader follows a link to `p-x.html#block-id`
- **THEN** plugins are notified before the block is revealed and focused

#### Scenario: Stale response

- **WHEN** the reader clicks link A and then link B before A's response arrives
- **THEN** page B is shown and A's response is discarded

### Requirement: New build during a visit

When a fetched page's `revision` differs from the current page's, the host SHALL keep the current page and show a notice with a link that loads the destination as an ordinary page load.

#### Scenario: Site republished

- **WHEN** the site is republished while a recording plays and the reader then follows a link
- **THEN** the recording keeps playing and a notice offers to open the new version of the page

### Requirement: Host API

The host passed to `setup` SHALL provide `apiVersion` (`1`), `document`, `baseURL`, `onPageAdopted(listener)`, `onPageChanged(listener)`, `block(element)` and `persistentRegion(localId)`, and on a published site SHALL NOT provide `edit`, `text`, `insert`, `remove`, `getBlockProperty`, `upsertBlockProperty`, `removeBlockProperty`, `registerSlashCommand`, `registerCommandPalette`, `registerCommandShortcut`, `registerBlockContextMenuItem`, `registerPageMenuItem`, `showMsg` or `closeMsg`. `onPageAdopted` SHALL call the listener synchronously for the current page and after every later adoption, with `page` (`id`, `title`, `url`), `main`, `revision`, the plugin's own `metadata` entry and the page's `signal`, and SHALL return a function that removes the listener. On a published site, `onPageChanged` SHALL never call its listener and SHALL return a function that removes it, and `block` SHALL return `{ uuid, line: null, version: null }` for the block that holds an element when that block carries a `#block-<uuid>` anchor, with `uuid` taken from the anchor, and SHALL return `null` for any other element. `persistentRegion` SHALL return an element outside `<main>` scoped to the calling plugin, kept across navigations, and a `dispose` function. On page unload the host SHALL abort the page signal, call every plugin's cleanup once and remove its regions.

#### Scenario: Listener count stays flat

- **WHEN** a reader makes 20 same-document navigations
- **THEN** each plugin listener runs once per adoption and the number of document event listeners after the 20th navigation equals the number after the first

#### Scenario: Setup failure

- **WHEN** a plugin's `setup` throws after creating a persistent region
- **THEN** the host removes that region, logs a diagnostic, and other plugins and navigation keep working

#### Scenario: Published host offers no edit

- **WHEN** a plugin's `setup` runs on a published page
- **THEN** `host.edit`, `host.text`, `host.insert`, `host.remove`, `host.getBlockProperty`, `host.upsertBlockProperty`, `host.removeBlockProperty`, `host.registerSlashCommand`, `host.registerCommandPalette`, `host.registerCommandShortcut`, `host.registerBlockContextMenuItem`, `host.registerPageMenuItem`, `host.showMsg` and `host.closeMsg` are undefined, `host.onPageChanged` returns a remover and never calls its listener, and a plugin with `apiVersion` `1` that uses none of these members works as before

#### Scenario: Block name on a published page

- **WHEN** a plugin calls `host.block` on an element inside a published block that carries a `#block-<uuid>` anchor, and on an element inside a block without one
- **THEN** it receives the block's `uuid` with `line` and `version` `null` for the first, and `null` for the second

### Requirement: Page initializers

`lsg`'s per-page browser behavior that reads the page's `<main>` SHALL be registered as initializers that receive the page's `<main>` and signal, so the same behavior runs after a full load and after a same-document navigation. The registered initializers SHALL cover the remembered Properties choice, outline disclosure and zoom, references, All pages, theme controls, queries, journals and the right sidebar's Page graph card. Initializers SHALL remove their page-specific listeners when the signal aborts. Videos, YouTube timestamps, View as slides, flashcard reviews and the right sidebar's other cards SHALL keep working after a same-document navigation. The existing cancelable `lsg:media-seek` event SHALL keep its current behavior.

#### Scenario: Collapse after navigation

- **WHEN** a reader navigates in-document to a page with collapsed blocks and clicks a disclosure arrow
- **THEN** the block expands as it does after a full page load

#### Scenario: Page graph after navigation

- **WHEN** the right sidebar shows a Page graph card and the reader navigates in-document to another page
- **THEN** the card draws the new page's graph and the previous drawing's layout worker ends

#### Scenario: Page graph in a closed sidebar

- **WHEN** the right sidebar holds a Page graph card but is closed, the reader navigates in-document to another page, and then opens the sidebar
- **THEN** the card draws the page the reader is on

#### Scenario: Document-level features after navigation

- **WHEN** a reader navigates in-document to a page with a video, a YouTube timestamp, a flashcard deck or page links
- **THEN** Play loads the video, the timestamp loads it at that time, View as slides shows the page's blocks, the deck opens a review, and a Shift-click on a page link adds its card to the right sidebar, as after a full page load

### Requirement: Plugin budgets

A publication with one fixture plugin SHALL keep the host module at or under 4 KB gzip, keep each page's first-paint bytes within the existing `[desktop]` and `[phone]` budgets, and complete a same-document navigation (after the response arrives) within 50 ms on the phone profile. The parity harness SHALL measure these and the no-plugin overhead in CI.

#### Scenario: Budgets in CI

- **WHEN** `mise run ci` runs the parity budget checks
- **THEN** the `[plugins]` rows pass for host size, first-paint bytes and navigation time, and a build without plugins shows zero added bytes per page

### Requirement: Renderer slots

The host passed to `setup` SHALL also provide `onMacroRendererSlotted(listener)`, on a published site and in the live web view, as Logseq 0.10.15's `logseq.App.onMacroRendererSlotted` gives a plugin each `{{renderer …}}` slot ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L520-L545)). It SHALL call the listener at once for each `span.lsg-renderer` in the current `<main>`, in document order, and again for each slot of every later adopted page, after `lsg`'s page initializers and the plugin's `onPageAdopted` listeners run. Each call SHALL pass `element` (the slot), `arguments` (the list its `data-lsg-renderer` holds, or an empty list when the attribute is not a JSON list), `block` (what `host.block(element)` returns), `page` (`id`, `title`, `url`) and a `signal` that aborts no later than the plugin's page signal. `onMacroRendererSlotted` SHALL return a function that removes the listener. A listener registered inside an `onPageAdopted` listener SHALL run once for each slot of that adoption, not twice. A listener that throws SHALL be logged under the plugin's id without stopping other listeners. A slot that no listener fills SHALL stay empty. `host.block` on an element inside a slot SHALL name the block that holds the slot, and lists a plugin draws inside a slot SHALL keep the browser's own list styles, not the outline's. The host's `apiVersion` SHALL stay `1`.

#### Scenario: A plugin fills its slot

- **WHEN** a page holds `- {{renderer :kanban, todo}}` and a plugin registers a listener that draws into `element` when `arguments[0]` is `:kanban`
- **THEN** the listener runs once with `arguments` `[":kanban", "todo"]`, and the slot shows what the plugin drew

#### Scenario: A slot no plugin fills

- **WHEN** a page holds `{{renderer :other}}` and no plugin draws for `:other`
- **THEN** the slot stays empty and the page shows nothing in its place

#### Scenario: Slots on the next page

- **WHEN** the reader follows a link from a page with a slot to another page with a slot
- **THEN** the listener runs for the new page's slot, and the signal it received for the first page's slot is aborted

#### Scenario: A plugin draws a list

- **WHEN** a plugin draws a `<ul>` with `<li>` items into a slot
- **THEN** the items show the browser's own list markers without the outline's bullets and indentation, the block that holds the slot keeps its bullet, and `host.block` on an item names that block

#### Scenario: A slot in a block with an id

- **WHEN** a slot sits in a block whose properties include `id:: 6730a1b2-0000-4000-8000-000000000002`
- **THEN** the listener's `block` is `{ uuid: "6730a1b2-0000-4000-8000-000000000002", line: null, version: null }` on a published site
