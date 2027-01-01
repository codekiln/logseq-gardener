## 1. Server

- [x] 1.1 Read `lines` on a `cycle` request as the selected blocks, and keep `remove` reading it as before
- [x] 1.2 Plan each selected block's next task state over the shown version's text, skip blocks with no text, and send one edit
- [x] 1.3 Test one edit for several markers, a clock, an empty selection and a stale line in `tests/lsp_live_view.rs`

## 2. Browser

- [x] 2.1 Send `Mod+Enter` on a selection as one `cycle` request with every selected line, and select the same blocks again by path once the page is drawn
- [x] 2.2 Check the selection in Chromium in `mise run live:cycle-browser-test`

## 3. Docs

- [x] 3.1 Add the key to the selection keys in `lsg/How-To/See-a-Page-Live-in-a-Browser`
- [x] 3.2 Update the Cycle the marker row on the Tasks page of the Logseq-Desktop-in-Neovim audit
- [x] 3.3 Write the journal entry and the Changelog bullet
