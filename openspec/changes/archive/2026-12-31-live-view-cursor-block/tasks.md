## 1. Language server

- [x] 1.1 Add `lsg.liveCursor`: list it in the server's commands, check the leader as `lsg.liveFollow` does, and send the site thread `Cursor`
- [x] 1.2 In the site thread, remember the last line for each page's file, forget them all when following goes off or another editor leads, send `{ "cursor": line }` to that route's streams after the batch's redraws, and send it to each new subscriber
- [x] 1.3 In `live.js` and `live.css`, mark the block that holds the line with `block-highlight`, open the collapsed blocks around it, scroll it into view when off screen, and mark again after each update that changes blocks
- [x] 1.4 Tests in `tests/lsp_live_view.rs` and `tests/live-view.test.cjs` for the spec's scenarios

## 2. Neovim plugin

- [x] 2.1 `live.lua`: find the block's first line, send `lsg.liveCursor` on `CursorMoved` and `CursorMovedI` when it changes, and again on entering a buffer and turning the switch on
- [x] 2.2 A plugin test for sending only on a block change and for the switch

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser`, the audit row, the `<leader>uV` keymap page and the option's comment
- [x] 3.2 Journal entry file and Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
