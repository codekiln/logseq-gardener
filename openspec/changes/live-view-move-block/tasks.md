## 1. Language server

- [x] 1.1 In `blocks.rs`, add `Action::Move { up }`, ported from `move_block` in `lua/lsg/outline.lua`, with unit tests for each case of the requirement
- [x] 1.2 Take `move-up` and `move-down` in `/_lsg/live/edit` and map them to the new action
- [x] 1.3 Tests in `tests/lsp_live_view.rs`: a move up, a move with typed text in one edit, and the first block that stays

## 2. Browser

- [x] 2.1 In `live.js`, send `move-up` and `move-down` on `Mod+Shift+Up/Down` on macOS and `Alt+Shift+Up/Down` elsewhere, and reopen the editor on the moved block

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit row for moving blocks
- [x] 3.2 Journal entry file and Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
