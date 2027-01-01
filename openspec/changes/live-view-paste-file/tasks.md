## 1. Take a file's bytes in `lsg lsp`

- [x] 1.1 Change `copy_to_assets` in `commands.rs` to copy from a reader, keeping `lsg.addAsset`'s behavior and tests
- [x] 1.2 Add `POST /_lsg/live/asset` in `http.rs`: check the token before reading, refuse an absolute or `..` page path and a missing name, stream exactly `Content-Length` bytes into `assets/`, and answer with the path and link
- [x] 1.3 Test in `tests/lsp_live_assets.rs`: an image lands with its bytes and its `!` link, a zip gets a link without `!`, no token copies nothing, a `..` page path copies nothing, and a short body leaves no file

## 2. Paste and drop in the browser

- [x] 2.1 In `live.js`, on a paste with files and no text or HTML, and on a drop with files, post each file and insert each link at the caret with Logseq's spacing
- [x] 2.2 Add `.mise/tasks/live/asset-browser-test.py` that pastes an image, drops a PDF, drops two files and pastes a file with text, and run it in CI

## 3. Try it and document it

- [x] 3.1 Try a paste and a drop with `mise run nvim:try --garden` on a copy of logseq-encode-garden and Chromium
- [x] 3.2 Update the asset audit page under `lsg/Ref/Logseq-Desktop-in-Neovim` and the How-To `lsg/How-To/See-a-Page-Live-in-a-Browser`; the book's live-view lesson is a guided practice run with no step for a file, so it stays as it is
- [x] 3.3 Add the journal entry and the Changelog bullet
