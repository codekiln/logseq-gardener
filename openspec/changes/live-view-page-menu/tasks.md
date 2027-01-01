## 1. Server

- [x] 1.1 Ask the editor to add the page to the favorites with `lsg/favorite`, answered in `lua/lsg/server.lua` by `\F`'s code, and to open a file with `window/showDocument` and `external: true`
- [x] 1.2 Add `live/page_menu.rs`: whether leading properties set `public:: true`, the text with `public::` set, the page's menu state and the favorite and opening requests, with unit tests for each `public::` scenario
- [x] 1.3 Add the `/_lsg/live/page-menu` route, `GET` for the state and `POST` for an item, behind the live view's token, in `http.rs`, and its request to the main loop in `mod.rs`
- [x] 1.4 Add the `public` edit action to the edit route and `send_edit`
- [x] 1.5 Integration tests for the route: the state, a favorite toggle and the `window/showDocument` requests

## 2. Browser

- [x] 2.1 Add the page items to More in `live.js`, labelled from the state, absent while zoomed, with Copy page URL built in the browser
- [x] 2.2 A browser test that opens More, checks the items and their labels, and runs Make public

## 3. Docs and try

- [x] 3.1 Update the live view's How-To and the audit rows for favorites and the page menu
- [ ] 3.2 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
- [x] 3.3 Open a follow-up issue for the page menu on a right-click of the page title
- [ ] 3.4 Write the journal entry file and the pull request's Changelog bullet
