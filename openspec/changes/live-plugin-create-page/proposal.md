## Why

A Logseq plugin that makes pages, such as one that adds a page for a book or a meeting, calls `logseq.Editor.createPage` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L738-L748)). `lsg`'s plugin host can read and edit pages but can't make one, so such a plugin fails in the live view. [Issue #2493](https://github.com/codekiln/logseq-gardener/issues/2493) asks for the call, a step of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The live view's plugin host gains `host.createPage(name, properties, options)`, with Logseq's arguments and an answer shaped as `host.getPage`'s.
- A name that finds a page, by any letter case or as an alias, answers with that page and changes nothing, as in Logseq.
- `lsg lsp` writes the new page's file when Logseq 0.10.15 would write it: when the call gives properties. It writes the properties, and an empty block after them unless `createFirstBlock` is `false`. It refuses when the file or an open buffer already holds the path.
- With `redirect`, which is the default, the Neovim that leads the view opens the page, as a click on a link to it does, and the browser goes to the page.
- Docs: `lsg/Ref/Plugin-Host-API`. The Logseq Desktop in Neovim audit covers what a person does in Logseq, not the plugin API, so it has no row to change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirement `Making a page from a plugin`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `host.mjs` (the call), `http.rs` (a `POST /_lsg/live/create-page` request), `mod.rs` and `pages.rs` (finding or making the page, writing the file), `site.rs` (the new page's route once the site is prepared again), `live.js` (going to the route).
- `crates/logseq-gardener-lsp/src/features/watch.rs`: reads the new file into the index at once.
- `crates/logseq-gardener-sdk/src/site/host.mjs`: passes the call through in the live view.
- Tests: `tests/lsp_live_view.rs`, `.mise/tasks/live/plugin-browser-test.py`.
- Docs: `logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
