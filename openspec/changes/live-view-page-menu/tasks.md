## 1. Server

- [ ] 1.1 Split `lsg.toggleFavorite`'s body into a function that takes the page's title, in `commands.rs`
- [ ] 1.2 Add `live/page_menu.rs`: whether leading properties set `public:: true`, the text with `public::` set, the page's menu state and the favorite and opening items, with unit tests for each `public::` scenario
- [ ] 1.3 Add the `/_lsg/live/page-menu` route, `GET` for the state and `POST` for an item, behind the live view's token, in `http.rs`, and its request to the main loop in `mod.rs`
- [ ] 1.4 Add the `public` edit action to the edit route and `send_edit`
- [ ] 1.5 Integration tests for the route: the state, a favorite toggle and the `window/showDocument` requests

## 2. Browser

- [ ] 2.1 Add the page items to More in `live.js`, labelled from the state, absent while zoomed, with Copy page URL built in the browser
- [ ] 2.2 A browser test that opens More, checks the items and their labels, and runs Make public

## 3. Docs and try

- [ ] 3.1 Update the live view's How-To and the audit rows for favorites and the page menu
- [ ] 3.2 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
- [ ] 3.3 Open a follow-up issue for the page menu on a right-click of the page title
- [ ] 3.4 Write the journal entry file and the pull request's Changelog bullet
