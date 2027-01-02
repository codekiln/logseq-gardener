## Why

A Logseq plugin that folds or unfolds blocks, such as one that folds every finished task, can't do so in the live view: the host has no call for it, though a person can fold a block there by its arrow or with `Mod+;` ([Issue #2544](https://github.com/codekiln/logseq-gardener/issues/2544), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Logseq 0.10.15 gives plugins `logseq.Editor.setBlockCollapsed` for this ([`LSPlugin.ts`](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L718-L731)).

## What Changes

- The live plugin host gains `host.setBlockCollapsed(block, flag)`, with Logseq's name and arguments. `flag` is `true`, `false`, `'toggle'` or `{ flag }` holding one of them.
- The call reads the block with `host.text` and sends the fold request the arrow sends, so `lsg lsp` writes or removes `collapsed:: true`, unsaved, and the promise settles `landed`, `stale`, `refused` or `timeout` as `host.edit` does.
- A fold request leaves a block without children open, as Logseq's `collapse-block!` does. The arrow and the fold keys already skip such blocks in the browser; now `lsg lsp` skips them too.
- The published host offers no `setBlockCollapsed`, and the host API stays at version `1`.
- The Plugin Host API reference documents the call and the How-To for site plugins names it, and the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-plugin-host`: a new requirement for folding and unfolding a block from a plugin.
- `live-web-view`: the fold request leaves a block without children open.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/host.mjs` and `blocks.rs`. No new route.
- Node tests in `tests/live-host.test.cjs`, a Rust test in `blocks.rs`, and a case in `mise run live:plugin-browser-test`.
- Docs: `lsg/Ref/Plugin-Host-API` and `lsg/How-To/Add-a-Site-Plugin`; the Logseq-Desktop-in-Neovim audit has no area for plugins, so it doesn't change.
