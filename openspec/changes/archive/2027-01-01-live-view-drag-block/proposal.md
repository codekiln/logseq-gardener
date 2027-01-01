## Why

In Logseq, a person reorganizes a page by dragging a block's bullet to where the block belongs, with its children. The live view can only move a block one step at a time, with `Mod+Shift+Up`, `Mod+Shift+Down` or Tab, so a long move takes many key presses. The live view aims to feel like Logseq 0.10.15 ([Issue #1306 · Epic: grow lsg into a live LazyVim and web editor](https://github.com/codekiln/logseq-gardener/issues/1306)), and [Issue #2444 · Drag a block by its bullet to another place on the page](https://github.com/codekiln/logseq-gardener/issues/2444) asks for the drag. Neovim holds the page text, so the drop has to reach Neovim as one edit, as the move keys already do; the design's Context compares the ways to send it.

## What Changes

- A block's bullet in the live view's outline can be dragged. While it is dragged, a line shows where it will land: before the first block of a list, after a block as its next sibling, or as a block's first child when the pointer is far enough to the right, as Logseq 0.10.15 decides.
- Dropping sends one edit request with the dragged blocks, the target block and where they go. `lsg lsp` moves the blocks with their children, re-indents them for their new level, and sends Neovim one `workspace/applyEdit`, so one `u` undoes the move.
- Dragging a selected block drags every selected block.
- A drop on the dragged blocks or inside them changes nothing.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: adds a requirement for dragging blocks by their bullets within the page.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js` and `live.css`: drag events on bullets, the drop line and the request.
- `crates/logseq-gardener-lsp/src/features/live/http.rs`, `mod.rs` and `blocks.rs`: the `drop` edit action and the function that plans it.
- Tests in `blocks.rs` and a browser test under `.mise/tasks/live/`.
- The live view's How-To and the Outline editing audit page.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
