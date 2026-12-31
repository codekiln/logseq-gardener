## 1. Server

- [x] 1.1 Split `completion::items_at` so `found_at` returns the context and the ranked candidates, and `items_at` turns them into items as before
- [x] 1.2 In `live/complete.rs`, answer `/` and `<` contexts: apply each candidate's `insert` and `block_edits` to the edited text, and give `content` and `stops` when only the block's lines change, or `buffer: true` otherwise
- [x] 1.3 Add the `command` edit action with `caret` and `label` in `http.rs`, and in `mod.rs` run the completion again, apply the command with that label, and send it as one edit that opens the editor where the command's cursor lands
- [x] 1.4 Unit-test the apply and the stops in `complete.rs`, and the requests in `tests/lsp_live_view.rs`: a task marker, a heading, a link's stops, a block command, a template that goes to the buffer, a label no longer offered, and `((` with no items

## 2. Browser

- [x] 2.1 In `live.js`, ask on `/` and on a line that starts with `<`
- [x] 2.2 Write a picked command's `content` into the editor with the caret at its first stop, and move through later stops with `Tab`, shifting them as the person types
- [x] 2.3 Send a `buffer` item with `send('command')`, and open the editor where the answer says

## 3. Docs and try

- [x] 3.1 Try it with `mise run nvim:try --garden <copy>` on a copy of logseq-encode-garden
- [x] 3.2 Update `lsg/How-To/See-a-Page-Live-in-a-Browser`, the book's live view lesson and the audit row, write the journal entry file, and the Changelog bullet
