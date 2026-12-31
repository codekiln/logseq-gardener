## Why

A site plugin in the live web view can replace a block's text but can't read it first. The page shows the block rendered, with link brackets gone and properties in a table, so a plugin that changes part of a block, such as `TODO` to `DONE`, would rebuild the source from HTML and lose markup. Logseq 0.10.15 pairs `updateBlock` with `getBlock`, whose `content` is the block's source. A read must return exactly what an edit replaces, from the unsaved buffer, so a read and an edit together lose nothing. The design's Context compares the names and result shapes that were weighed.

## What Changes

- The live web view's plugin host gains `host.text(block)`, which returns a promise of the block's own text, in the form `host.edit` takes, and a name for the block that `host.edit` accepts at once.
- The text comes from the Neovim buffer, unsaved changes included, through the endpoint the view's own block editor already reads.
- A published site's host has no `text`, as it has no `edit`.
- The Plugin Host API reference and How To Add a Site Plugin show a plugin that reads a block, changes part of it and writes it back.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirement that a plugin can read a block's own text.
- `published-plugin-host`: the published host offers no `text`, as it offers no `edit`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/host.mjs` (the live module) and `crates/logseq-gardener-sdk/src/site/host.mjs` (the host object).
- `.mise/tasks/live/plugin-browser-test.py` and `.mise/tasks/plugins/browser-test.py`.
- `logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md` and `lsg___How-To___Add-a-Site-Plugin.md`.
- No change to the language server: `GET /_lsg/live/block` already answers.

## Citations

- [My/Principle/Simplify/Minimize Surface Area](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Minimize%20Surface%20Area.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
