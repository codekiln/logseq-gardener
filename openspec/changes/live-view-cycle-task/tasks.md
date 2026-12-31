## 1. Language server

- [x] 1.1 In `task_markers.rs`, add `GardenIndex::next_task_state_in`, which plans the next task state on a given text and writes the garden's first marker at the start of a block with no text to mark, with unit tests
- [x] 1.2 Take `cycle` in `/_lsg/live/edit`: put the text in the block, then apply the planned step, in one edit
- [x] 1.3 Tests in `tests/lsp_live_view.rs`: typed text and the marker in one edit under each workflow, a running task that closes its clock, an empty block, and a block that opens a code fence

## 2. Browser

- [x] 2.1 In `live.js`, send `cycle` on `Mod+Enter` and reopen the editor on the block with Logseq's caret
- [x] 2.2 Add `mise run live:cycle-browser-test`, which checks the key in Chromium under each workflow, and run it in CI

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the task-cycling row of the audit
- [x] 3.2 Journal entry file and Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
