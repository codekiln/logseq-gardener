## Why

A Logseq plugin often shows content from a page other than the one open, such as a project's open tasks drawn in a journal. Logseq 0.10.15 gives plugins `logseq.Editor.getPage` and `getPageBlocksTree` for that. The live view's plugin host reads only the open page, so a plugin there can't do it ([Issue #2390](https://github.com/codekiln/logseq-gardener/issues/2390), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). The `{{renderer}}` slots added in [Issue #2389](https://github.com/codekiln/logseq-gardener/issues/2389) give plugins a place to draw, and this gives them something to draw. The weak point is name lookup: Logseq looks a page up by its exact lower-case name, so an alias returns the alias's own empty page. The issue asked for alias resolution, and the design's Context explains why this follows Logseq instead.

## What Changes

- The live plugin host adds `host.getPage(name)`, which returns the page's `name`, `originalName`, `journal?`, `journalDay`, `properties`, `alias` and `file`, or `null`, as Logseq's `getPage` does.
- The live plugin host adds `host.getPageBlocksTree(name)`, which returns the page's blocks as a tree, each with `content`, `properties`, `uuid`, `children` and a `block` name. On the page the live view shows, the name carries the block's line and the page version, so `host.text` and `host.edit` accept it.
- The live view's server answers both from `lsg lsp`'s index, which holds each page's unsaved Neovim text.
- The Plugin Host API reference, the plugins row of the Logseq Desktop in Neovim audit and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: new requirements for reading another page and its blocks.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/http.rs`: a `GET /_lsg/live/page` route.
- `crates/logseq-gardener-lsp/src/features/live/mod.rs` and a new `pages.rs`: name lookup and the block tree.
- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `crates/logseq-gardener-sdk/src/site/host.mjs`: the two host calls.
- Tests: unit tests for the tree, integration tests in `tests/lsp_live_view.rs`, and a case in `mise run live:plugin-browser-test`.
- Docs: `lsg/Ref/Plugin-Host-API` and the audit page for plugins.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
