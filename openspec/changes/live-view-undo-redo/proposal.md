## Why

A person who edits a page in the live view can't take a mistake back from the browser ([Issue #2242](https://github.com/codekiln/logseq-gardener/issues/2242), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). A block moved or deleted with the outline keys stays that way until the person finds the change in Neovim and undoes it there. Logseq 0.10.15 undoes with `Mod+Z` and redoes with `Mod+Shift+Z` or `Mod+Y` anywhere on the page ([`config.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L334-L338)). The browser could keep a history of its own, but Neovim already holds the page's history, including every change typed there, so the view asks Neovim to undo instead. The design's Context compares the two.

## What Changes

- In the live view, `Mod+Z` undoes the last change to the page, and `Mod+Shift+Z` or `Mod+Y` redoes it, outside the block editor and in it. In the editor, changed text is sent first, as Logseq saves the block before it undoes, and the editor closes.
- `lsg lsp` gains an `lsg/undo` request that it sends to the editor that made the page's latest version, and settles from that editor's next change, as browser edits settle.
- The Neovim plugin answers `lsg/undo` by running `:undo` or `:redo` in the buffer.
- An editor that doesn't answer the request, such as Neovim without the plugin, gets a message in the browser saying undo needs the plugin.
- The book's live-view lesson and the audit row for undo say so; the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement for undo and redo from the browser.
- `neovim-plugin`: a new requirement for answering the live view's undo request.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`mod.rs`, `http.rs`, `live.js`).
- `lua/lsg/live.lua` and `lua/lsg/server.lua`.
- `tests/lsp_live_view.rs`, `tests/lsp/client.rs`, a new `tests/nvim/live_undo.lua` and `.mise/tasks/lsp/nvim-check`.
- Docs: the live-view lesson of the book and the Logseq-Desktop-in-Neovim audit.

## Citations

- [Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [Parity With Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
