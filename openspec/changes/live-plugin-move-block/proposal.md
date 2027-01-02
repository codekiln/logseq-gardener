## Why

A Logseq plugin that reorders blocks, such as one that sorts a list of tasks or moves finished tasks to the end, calls `logseq.Editor.moveBlock` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L773-L777)). `lsg`'s plugin host can insert, edit and remove blocks, but a plugin can only move one by removing it and inserting a copy, which takes two undo steps in Neovim and loses the block's children unless the plugin copies them too. [Issue #2520](https://github.com/codekiln/logseq-gardener/issues/2520) asks for the call, a step of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The live view's plugin host gains `host.moveBlock(src, target, { before, children })`, which names blocks as `host.getBlockProperty` does: a uuid, or a name from `host.block`.
- The host sends the `drop` edit the live view's drag already sends, with `top`, `nested` or `sibling` for Logseq's three places, so the move is one edit and one undo step in Neovim.
- The server follows the target's name through later changes, as it already follows the moved block's.
- A block that isn't on the page the live view shows, such as one on another page, moves nothing and logs a warning under the plugin's id.
- Docs: `lsg/Ref/Plugin-Host-API`. The Logseq Desktop in Neovim audit covers what a person does in Logseq, not the plugin API, so it has no row to change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirement `Moving a block from a plugin`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `host.mjs` (the call, added through `extend`), `http.rs` (the `drop` edit's `target_version`), `mod.rs` (following the target's name).
- Tests: `tests/lsp_live_view.rs`, `.mise/tasks/live/plugin-browser-test.py`.
- Docs: `logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
