## 1. Server

- [x] 1.1 In `complete.rs`, answer block-reference contexts: each item's range, `text`, `documentation`, and `write` for a block without an id; leave out the edited block and its parents by the caret mapped to the buffer text
- [x] 1.2 In `commands.rs`, expose the id-only path of `lsg.writeBlockId` for the live view
- [x] 1.3 Take `ids` in `/_lsg/live/edit`; keep the writes whose reference the text holds; insert same-page `id::` lines before planning the edit; send other-page writes after the edit
- [x] 1.4 Test in `tests/lsp_live_view.rs`: items after `((` with documentation and `write`, an other-page write, a same-page write in one edit, a dropped write, and the edited block left out

## 2. Browser

- [x] 2.1 In `live.js`, ask after `((`, keep each chosen item's `write`, and send the kept writes with the edit
- [x] 2.2 Show the selected item's documentation in a panel beside the menu, styled in `live.css`

## 3. Docs and try

- [x] 3.1 Try it with `mise run nvim:try --garden <copy>` on a copy of logseq-encode-garden
- [x] 3.2 Update `lsg/How-To/See-a-Page-Live-in-a-Browser`, the audit row, lesson 11, and write the journal entry file
