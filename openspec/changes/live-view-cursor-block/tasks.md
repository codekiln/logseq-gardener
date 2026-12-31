## 1. Language server

- [ ] 1.1 Add `lsg.liveCursor`: list it in the server's commands, check the leader as `lsg.liveFollow` does, and send the site thread `Cursor`
- [ ] 1.2 In the site thread, remember the last line for each route, send `{ "cursor": line }` to that route's streams after the batch's redraws, and send it to each new subscriber
- [ ] 1.3 In `live.js` and `live.css`, mark the block that holds the line with `block-highlight`, scroll it into view when off screen, and mark again after each update that changes blocks
- [ ] 1.4 Tests in `tests/lsp_live_view.rs` and `tests/live-view.test.cjs` for the spec's scenarios

## 2. Neovim plugin

- [ ] 2.1 `live.lua`: find the block's first line, send `lsg.liveCursor` on `CursorMoved` and `CursorMovedI` when it changes, and again on entering a buffer and turning the switch on
- [ ] 2.2 A plugin test for sending only on a block change and for the switch

## 3. Docs and try

- [ ] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser`, the audit row, the `<leader>uV` keymap page and the option's comment
- [ ] 3.2 Journal entry file and Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
