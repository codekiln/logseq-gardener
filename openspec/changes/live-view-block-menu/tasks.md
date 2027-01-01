## 1. Language server

- [x] 1.1 In the SDK, build `BlockReferences` and the number-list toggle for a list of block starts over a page's text, with unit tests
- [x] 1.2 In `blocks.rs`, add `card_all`, which adds `#card` to each block that doesn't name the `card` page, with unit tests
- [x] 1.3 Take `reference`, `references`, `embeds`, `number-list` and `card` with `lines` on `/_lsg/live/edit`, each sent as one edit, with `text` in the answer for the references
- [x] 1.4 Tests in `tests/lsp_live_view.rs`: a reference to a block without an id and with one, references to several blocks, a card and a number list

## 2. Browser

- [x] 2.1 In `live.js` and `live.css`, draw the block menu and the selection menu from one list of items, open them on a right-click, and close them with `Escape` or a click outside
- [x] 2.2 Add `mise run live:block-menu-browser-test`, which checks each item in Chromium, and run it in CI

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit's rows for the block menu
- [x] 3.2 Journal entry file and Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
