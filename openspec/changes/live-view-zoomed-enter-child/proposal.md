## Why

In the live view, Enter on the block you zoomed into adds the new block beside it, outside the zoom, and the view zooms out so the editor stays visible. Logseq 0.10.15 adds the new block as the zoomed block's first child, so you keep writing inside the zoom ([Issue #2399 · Add a child with Enter on the zoomed block in the live view, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/2399)).

## What Changes

- Enter in the block editor of the zoomed block sends the split with a `child` flag.
- `lsg lsp`'s split puts the new block first among the block's children when the request carries `child`, even when the block has no children or writes `collapsed:: true`, and even with the cursor at the start of the text.
- The view stays zoomed and opens the editor on the new child.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: Enter on the zoomed block adds a first child instead of a block after it.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`: the Enter key's split request.
- `crates/logseq-gardener-lsp/src/features/live/http.rs`, `mod.rs` and `blocks.rs`: the edit request's new flag and the split that honors it.
- Tests in `blocks.rs` and the live view's browser test for zoom.
- The live view's How-To and the Outline editing audit page.
