## 1. SDK

- [x] 1.1 Add `block_export.rs`: the shared steps of `common.cljs`, the text, OPML and HTML exporters, and the XML printer, with unit tests for each format and option
- [x] 1.2 Implement `ExportSource` for `GardenIndex`: a block with its children by id, and a page's text by name

## 2. Language server

- [x] 2.1 Answer `GET /_lsg/live/export` in `http.rs` and `mod.rs` from the shown version, keeping `id::` lines
- [x] 2.2 Tests in `tests/lsp_live_view.rs`: text with options, OPML, HTML, a block reference, and a stale version

## 3. Browser

- [x] 3.1 In `live.js` and `live.css`, add Copy / Export as.. to both menus and draw the export dialog with its options, Copy to clipboard and Save to file
- [x] 3.2 Check the dialog in `mise run live:block-menu-browser-test`

## 4. Docs and try

- [x] 4.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit's block menu row; file the PNG follow-up, [Issue #2408](https://github.com/codekiln/logseq-gardener/issues/2408)
- [x] 4.2 Journal entry file and Changelog bullet
- [x] 4.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
