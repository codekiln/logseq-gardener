## 1. Language server

- [x] 1.1 In `blocks.rs`, add a function that adds or removes `collapsed:: true` in a block's own text, with unit tests for a block with and without properties, an existing `collapsed::` line, and no change
- [x] 1.2 In `http.rs`, add `POST /_lsg/live/fold` and `ToMain::Fold`; in `mod.rs`, build the new text and send it through the text edit's path, answering `landed` at once when nothing changes
- [x] 1.3 Tests in `tests/lsp_live_view.rs` for folding, unfolding, the fold the file holds, and an older version

## 2. Browser

- [x] 2.1 In `live.js`, on a click on the arrow of a block with `data-lsg-line`, read the fold in the capture phase and post the new fold; report a result other than `landed` or `closed` beside the block
- [x] 2.2 A test in `tests/live-view.test.cjs` that a click on the arrow posts the fold and the view's cursor reveal posts none

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the live view's row in the Logseq Desktop in Neovim audit
- [x] 3.2 Journal entry file and Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
