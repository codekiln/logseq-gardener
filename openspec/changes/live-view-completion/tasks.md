## 1. Server

- [x] 1.1 Move the body of `textDocument/completion` into `items_at(server, uri, text, offset)` and call it from the handler
- [x] 1.2 Add `ToMain::Complete` and `POST /_lsg/live/complete` in `http.rs`, with the view's token
- [x] 1.3 In `mod.rs`, write the editor's text in place of the block's lines, run `items_at` for link, tag and property contexts, and map each item's range back to UTF-16 offsets in the editor's text
- [x] 1.4 Test the request in `tests/lsp_live_view.rs`: a page link, a tag, a property value, a slash command with no items, and a stale version

## 2. Browser

- [x] 2.1 In `live.js`, ask after each input when the line before the caret holds `[[`, `#` or `::`, and drop late answers
- [x] 2.2 Show the menu under the caret, with `Up`, `Down`, `Enter`, `Escape` and click, before the editor's other keys
- [x] 2.3 Style the menu in `live.css`

## 3. Docs and try

- [x] 3.1 Try it with `mise run nvim:try --garden <copy>` on a copy of logseq-encode-garden
- [x] 3.2 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit row, and write the journal entry file
