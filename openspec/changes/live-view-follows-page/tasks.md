## 1. Language server

- [x] 1.1 Remember the session that last sent `lsg.liveView` in the running view
- [x] 1.2 Add `lsg.liveFollow`: list it in the server's commands, resolve the URI to a garden path, and send the site thread `Follow` only from the leading session
- [x] 1.3 In the site thread, resolve the path to its route and send `{ "follow": route }` to every stream on another route
- [x] 1.4 In `live.js`, open the `follow` route unless a block editor is open
- [x] 1.5 Tests in `tests/lsp_live_view.rs`: the route reaches a browser, a file outside the garden sends nothing, a non-leading Neovim sends nothing, and the last `\V` leads

## 2. Neovim plugin

- [x] 2.1 `live_follow` option (on) and `keys.toggle_live_follow` (`<leader>uV`) in `init.lua`
- [x] 2.2 `live.lua`: remember the clients this Neovim opened the view through, send `lsg.liveFollow` on `BufEnter` and on `LspAttach` of the current buffer
- [x] 2.3 `lsg_live_follow` in `toggle.lua`; turning it on sends the current buffer
- [x] 2.4 A plugin test for sending and for the switch

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser`, the audit row and the keymap page for `<leader>uV`
- [x] 3.2 Journal entry file and Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
