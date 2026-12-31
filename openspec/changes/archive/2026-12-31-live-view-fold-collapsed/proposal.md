## Why

In the live view, a click on a block's arrow folds the block in the browser only. The page's `collapsed::` stays as it was, so the next redraw unfolds the block again, and Logseq and Neovim open the page with the old fold. In Logseq 0.10.15 the same click writes or removes `collapsed:: true` in the file ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1760-L1774), [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3482-L3508)). [Issue #2187](https://github.com/codekiln/logseq-gardener/issues/2187) asks for the same in the live view, part of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- A click on the arrow of a block of the page's own outline sends the view a fold request with the block's line, the page version the browser shows, and whether the block is now folded.
- `lsg lsp` adds or removes the block's `collapsed:: true` line and sends the edit to the editor that made that version, with `workspace/applyEdit`, as it sends a text edit from the browser. The buffer changes unsaved, as Neovim's fold keys change it.
- The browser hears `landed` or why the fold did not land, as it does for a text edit. On a page that no editor has open, the arrow folds in the browser only, as today.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: adds a requirement that a click on a block's arrow writes or removes `collapsed:: true` in the editor's buffer.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`blocks.rs`, `http.rs`, `mod.rs`, `live.js`)
- Tests: `tests/lsp_live_view.rs`, `tests/live-view.test.cjs`
- Docs: How To See a Page Live in a Browser, and the live view's row in the Logseq Desktop in Neovim audit
