## 1. Language server

- [x] 1.1 In `templates.rs`, add `GardenIndex::has_template`, with unit tests for letter case and a missing name
- [x] 1.2 In `blocks.rs`, add `with_property`, have `with_collapsed` use it, and add `with_template`, with unit tests
- [x] 1.3 Take `template` with `template` and `including_parent` on `/_lsg/live/edit`, answering `exists` for a taken name
- [x] 1.4 Tests in `tests/lsp_live_view.rs`: a template without children, one without its parent, a taken name, and a name with a line break

## 2. Browser

- [x] 2.1 In `live.js` and `live.css`, add Make a Template to the block menu and its form, with the switch for a block with children and the warning on `exists`
- [x] 2.2 Check the item in `mise run live:block-menu-browser-test`

## 3. Docs and try

- [ ] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit's block menu row
- [ ] 3.2 Journal entry file and Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
