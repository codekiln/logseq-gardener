## 1. Find the page at a route

- [x] 1.1 Add `PreviewSite::page(route)`, answering the source file or the title of a page, namespace page or reference-only page, and nothing for any other route, with a unit test
- [x] 1.2 Add `ToSite::Page(route, reply)` to the site thread

## 2. Open it in the leading Neovim

- [x] 2.1 Keep a `following` flag beside `leader`: set by `lsg.liveView`'s optional `{ "follow": … }`, on with `lsg.liveFollow`, off with `lsg.liveCursor` with no arguments
- [x] 2.2 Add `POST /_lsg/live/visit`, checked by the token, that asks the site thread for the page and sends `ToMain::Visit` to the main loop, answering `204`
- [x] 2.3 In the main loop, pick the source file or `destinations` of the title, and send the leader `window/showDocument` while following is on
- [x] 2.4 Tests in `tests/lsp_live_view.rs` for each scenario of the requirement
- [x] 2.5 Open the page `:default-home` names from the home route, and turn following on with `lsg.liveFollow` with no arguments

## 3. Browser and plugin

- [x] 3.1 In `live.js`, post a click on a link to another page of the view, and ignore a `follow` to the route the browser is leaving for
- [x] 3.2 Send `live_follow` as `follow` with `lsg.liveView` in `lua/lsg/live.lua`, with a test in `tests/nvim/`
- [x] 3.3 Try it with `mise run nvim:try --garden <copy of logseq-encode-garden>`: click a link in the browser, check Neovim opens the page and `<C-o>` returns, edit a block from the browser, and check `<leader>uV` off keeps Neovim still

## 4. Docs

- [x] 4.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit row the live view's two-way editing affects
- [x] 4.2 Write the journal entry file and the pull request's Changelog bullet
