## Why

A person who pastes a screenshot into the live view's block editor, or drops a PDF on it, gets nothing: the browser has the file's bytes, and `lsg lsp` adds an asset only from a path on disk ([Issue #2271](https://github.com/codekiln/logseq-gardener/issues/2271), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Logseq 0.10.15 saves a pasted or dropped file in `assets/` and writes its link at the caret ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L219-L259), [`upload-asset`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1530-L1559)). Neovim already does this with `lsg.addAsset`, so the live view is the one editor where a screenshot can't go into a page.

## What Changes

- In the live view's block editor, pasting a file, such as a screenshot, when the clipboard holds no text, or dropping files on the editor, saves each file in the garden's `assets/` folder under the name Logseq gives it and writes its link at the caret, as Logseq 0.10.15 does.
- The live view accepts a new request that carries a file's bytes, checked with the same token as its other requests, and writes the file under `assets/` without buffering it in memory.
- The asset audit page, the live view's How-To, the book's live-view lesson and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement for pasting and dropping files in the block editor.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`http.rs`, `live.js`) and the asset copy in `crates/logseq-gardener-lsp/src/features/commands.rs`, which both `lsg.addAsset` and the new request use.
- `tests/lsp_live_view.rs` and a new browser check under `.mise/tasks/live/`.
- Docs: the asset audit page under `lsg/Ref/Logseq-Desktop-in-Neovim`, the live view's How-To and the book's live-view lesson.

## Citations

- [Parity With Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
