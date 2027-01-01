## ADDED Requirements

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

## MODIFIED Requirements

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
