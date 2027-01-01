## 1. Language server

- [ ] 1.1 In `headings.rs`, add `set_headings_at` over a page's text and a list of block starts, with unit tests
- [ ] 1.2 Take `heading` with `heading` and `lines` on `/_lsg/live/edit`, sent as one edit
- [ ] 1.3 Tests in `tests/lsp_live_view.rs`: a level on one block, Auto replacing marks, Remove on two blocks, and a heading the block has already

## 2. Browser

- [ ] 2.1 In `live.js` and `live.css`, draw the heading row at the top of both menus, turn off the block's current heading, and move through the row with `Left` and `Right`
- [ ] 2.2 Check the row in `mise run live:block-menu-browser-test`

## 3. Docs and try

- [ ] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit's block menu row
- [ ] 3.2 Journal entry file and Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
