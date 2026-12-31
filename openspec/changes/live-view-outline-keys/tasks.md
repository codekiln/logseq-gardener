## 1. Language server

- [x] 1.1 Read `:editor/logical-outdenting?` into `GardenSettings`
- [x] 1.2 In `blocks.rs`, add the page's outline and the split, indent and outdent edits, each as the lines it replaces, the text it writes and the line of the block the editor opens on next, with unit tests that mirror `lua/lsg/outline.lua`
- [x] 1.3 Take an optional `action` and `rest` in `/_lsg/live/edit`; confirm a pending edit by the text it wrote from its first line; answer `landed` at once for an edit that changes nothing
- [x] 1.4 Tests in `tests/lsp_live_view.rs`: Enter at the end, in the middle, and on a block with children; Enter keeping `id::`; Tab and Shift+Tab with the children; Tab on the first block; logical outdenting; text and Tab in one edit

## 2. Browser

- [x] 2.1 In `live.js`, Escape and blur send the text; Enter, Tab and Shift+Tab send their action; Enter inside a code fence adds a line
- [x] 2.2 After a landed structure edit, open the editor on the named block once its version is drawn; make a new editor wait for an edit still on its way

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit row for the live view
- [x] 3.2 Journal entry file and Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
