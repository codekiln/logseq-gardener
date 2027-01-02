## Why

A Logseq plugin that follows a block reference, such as one that shows the block behind `((uuid))` or reads the properties of a block named in a setting, reads the block with `logseq.Editor.getBlock(uuid)` ([block.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api/block.cljs#L11-L28)) and its properties with `getBlockProperties(uuid)` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L755-L758)), and steps to its neighbors with `getPreviousSiblingBlock` and `getNextSiblingBlock` ([api.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/logseq/api.cljs#L714-L726)). In the live view a plugin can read a block only through a name from the page the view shows, or through a whole page's tree. [Issue #2576](https://github.com/codekiln/logseq-gardener/issues/2576) asks for these calls, a step of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The live view's plugin host gains `host.getBlock(block, { includeChildren })`, `host.getBlockProperties(block)`, `host.getPreviousSiblingBlock(block)` and `host.getNextSiblingBlock(block)`. `block` is a block name or a block's `uuid` as a string.
- Each answers a block in the shape `host.getPageBlocksTree` gives a block, plus `page`, the name of the page that holds it.
- A new route, `GET /_lsg/live/block-tree`, finds a block by its uuid through the garden index's `id::` entries, the ones behind the `((` menu, or by a name's line on the page the view shows, and answers with the block, its children and the blocks beside it.
- Docs: `lsg/Ref/Plugin-Host-API`. The Logseq Desktop in Neovim audit covers what a person does in Logseq, not the plugin API, so it has no row to change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirement `Reading a block by its uuid from a plugin`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `host.mjs` (the calls, added through `extend`), `http.rs` (the route) and `mod.rs` (finding the block).
- Tests: `tests/lsp_live_view.rs` and `tests/live-host-get-block.test.cjs`.
- Docs: `logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md`.
