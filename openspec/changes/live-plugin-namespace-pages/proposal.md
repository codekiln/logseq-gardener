## Why

A Logseq plugin that works with a namespace, such as one that lists every page under `Books/` in a `{{renderer}}` view or counts a project's pages, reads the namespace with `logseq.Editor.getPagesFromNamespace` or `getPagesTreeFromNamespace`. The live view's plugin host has neither call, so such a plugin can't run there ([Issue #2575](https://github.com/codekiln/logseq-gardener/issues/2575), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). `lsg lsp` already knows which pages a namespace holds, because the `{{namespace}}` hover in Neovim lists them.

## What Changes

- The live plugin host adds `host.getPagesFromNamespace(ns)`, which returns every page below `ns`, at every level, in the shape `host.getPage` returns, with `namespace` naming each page's parent.
- The live plugin host adds `host.getPagesTreeFromNamespace(ns)`, which returns the same pages as a tree: the pages directly below `ns`, each with `children`.
- The live view's server answers both from the index behind the `{{namespace}}` hover, so the live view and Neovim agree on which pages a namespace holds.
- The Plugin Host API reference, the plugins row of the Logseq Desktop in Neovim audit and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for listing the pages in a namespace.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/pages.rs`: the namespace's pages in `host.getPage`'s shape.
- `crates/logseq-gardener-lsp/src/features/live/http.rs` and `mod.rs`: a `GET /_lsg/live/namespace` route.
- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `crates/logseq-gardener-sdk/src/site/host.mjs`: the two host calls.
- Tests: unit tests in `pages.rs`, integration tests in `tests/lsp_live_view.rs` and a node test file of the call's own.
- Docs: `lsg/Ref/Plugin-Host-API` and the audit page for plugins.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
