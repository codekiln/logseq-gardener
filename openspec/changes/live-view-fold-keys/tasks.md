## 1. Language server

- [x] 1.1 In `blocks.rs`, add `fold_all`, which sets the fold of several blocks from the last up, with unit tests
- [x] 1.2 Take `lines` on `/_lsg/live/fold` and `collapse` and `expand` on `/_lsg/live/edit`, each sent as one edit
- [x] 1.3 Tests in `tests/lsp_live_view.rs`: several blocks in one fold request, a line that starts no block, and typed text with its fold in one edit

## 2. Browser

- [x] 2.1 In `live.js`, bind `Mod+Up` and `Mod+Down` in the block editor, on the selection and with nothing selected, and `t o` outside text fields
- [x] 2.2 Add `mise run live:fold-keys-browser-test`, which checks each key in Chromium, and run it in CI

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the folding row of the audit
- [x] 3.2 Journal entry file and Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
