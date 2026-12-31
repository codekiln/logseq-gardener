## 1. Server

- [x] 1.1 Add `POST /_lsg/live/undo` with `{ source, version, redo }` and a `ToMain::Undo` request in `http.rs`
- [x] 1.2 In `mod.rs`, send `lsg/undo` to the session behind the version and keep it pending; settle `landed` on that session's next change, `nothing` on `applied: false`, `unsupported` on an error or another answer, and `stale`, `closed` and `timeout` as edits do
- [x] 1.3 Let the test client answer a server request with a given result or error, and test each result in `tests/lsp_live_view.rs`

## 2. Browser

- [x] 2.1 In `live.js`, handle `Mod+Z`, `Mod+Shift+Z` and `Mod+Y` on the page outside other text fields, and in the block editor after sending changed text and closing the editor
- [x] 2.2 Show the `unsupported` message; stay quiet for `nothing`

## 3. Neovim plugin

- [x] 3.1 Answer `lsg/undo` in `lua/lsg/live.lua` and register the handler in `lua/lsg/server.lua`
- [x] 3.2 Add `tests/nvim/live_undo.lua` to `mise run lsp:nvim-check`

## 4. Docs and release

- [x] 4.1 Add undo and redo to the book's live-view lesson and the audit row for undo
- [x] 4.2 Write the journal entry file and the PR's Changelog bullet
- [x] 4.3 Try it with `mise run nvim:try` on a copy of logseq-encode-garden
