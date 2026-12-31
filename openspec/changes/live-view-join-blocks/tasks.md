## 1. Language server

- [ ] 1.1 In `blocks.rs`, add `join` for Backspace and Delete: the upper and lower blocks, the refused joins, the joined text and properties, the joined block's line and the join's place in UTF-16, with unit tests for each scenario
- [ ] 1.2 Take the `backspace` and `delete` actions in `/_lsg/live/edit`; carry `caret`, and no line after removing the first block, through the pending edit to the answer
- [ ] 1.3 Tests in `tests/lsp_live_view.rs`: Backspace joining and removing a block, Delete joining the next block, a refused join, and text typed before Backspace

## 2. Browser

- [ ] 2.1 In `live.js`, Backspace at the start and Delete at the end with nothing selected send their action; after a landed join, open the editor on the named block at `caret`, or leave it closed when the answer names no line

## 3. Docs and try

- [ ] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit row for the live view
- [ ] 3.2 Journal entry file and Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
