## Why

A Logseq plugin that adds an outline, such as one that imports a reading list, a meeting template or links with their notes, calls `logseq.Editor.insertBatchBlock` ([LSPlugin.ts](https://github.com/logseq/logseq/blob/0.10.15/libs/src/LSPlugin.ts#L694-L704)). In the live view a plugin can only call `host.insert` once for each block, waiting for each to land before it can name it as a parent, and each call is its own undo step in Neovim. [Issue #2547](https://github.com/codekiln/logseq-gardener/issues/2547) asks for the batch call, a step of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The live view's plugin host gains `host.insertBatch(block, batch, { sibling, before, keepUUID })`, where `batch` is one block or a list, each `{ content, properties, children }`, as Logseq's `insertBatchBlock` takes it.
- The whole tree goes into the Neovim buffer as one edit, unsaved, so one undo removes it. It goes where Logseq 0.10.15 puts it.
- Each block's `properties` become property lines under its first line. An `id` stays only with `keepUUID`, and the edit is refused when a block on the page already has that id.
- The promise settles with the names of the new top-level blocks.
- Docs: `lsg/Ref/Plugin-Host-API`. The Logseq Desktop in Neovim audit covers what a person does in Logseq, not the plugin API, so it has no row to change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: adds the requirement `Inserting a tree of blocks from a plugin`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `host.mjs` (the call, added through `extend`), `http.rs` (the `batch` edit), `mod.rs` (sending it), `blocks.rs` (placing the tree).
- Tests: unit tests in `blocks.rs`, `tests/lsp_live_view.rs`, `.mise/tasks/live/plugin-browser-test.py`.
- Docs: `logseq-gardener-docs/pages/lsg___Ref___Plugin-Host-API.md`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
