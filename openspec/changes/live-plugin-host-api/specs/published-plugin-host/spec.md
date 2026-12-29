## MODIFIED Requirements

### Requirement: Host API

The host passed to `setup` SHALL provide `apiVersion` (`1`), `document`, `baseURL`, `onPageAdopted(listener)`, `onPageChanged(listener)`, `block(element)` and `persistentRegion(localId)`, and on a published site SHALL NOT provide `edit`. `onPageAdopted` SHALL call the listener synchronously for the current page and after every later adoption, with `page` (`id`, `title`, `url`), `main`, `revision`, the plugin's own `metadata` entry and the page's `signal`, and SHALL return a function that removes the listener. On a published site, `onPageChanged` SHALL never call its listener and SHALL return a function that removes it, and `block` SHALL return `{ uuid, line: null, version: null }` for the block that holds an element, where `uuid` is the block's `id::` value or `null`, and `null` for an element outside every block. `persistentRegion` SHALL return an element outside `<main>` scoped to the calling plugin, kept across navigations, and a `dispose` function. On page unload the host SHALL abort the page signal, call every plugin's cleanup once and remove its regions.

#### Scenario: Listener count stays flat

- **WHEN** a reader makes 20 same-document navigations
- **THEN** each plugin listener runs once per adoption and the number of document event listeners after the 20th navigation equals the number after the first

#### Scenario: Setup failure

- **WHEN** a plugin's `setup` throws after creating a persistent region
- **THEN** the host removes that region, logs a diagnostic, and other plugins and navigation keep working

#### Scenario: Published host offers no edit

- **WHEN** a plugin's `setup` runs on a published page
- **THEN** `host.edit` is undefined, `host.onPageChanged` returns a remover and never calls its listener, and a plugin with `apiVersion` `1` that uses neither member works as before

#### Scenario: Block name on a published page

- **WHEN** a plugin calls `host.block` on an element inside a published block that has an `id::`
- **THEN** it receives the block's `uuid` with `line` and `version` `null`
