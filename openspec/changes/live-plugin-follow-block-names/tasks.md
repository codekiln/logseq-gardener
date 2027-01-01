## 1. Server

- [x] 1.1 Add `live/history.rs` with the step of a change against the text before it, and following a line through steps, with unit tests for typing in the block, appending a continuation line, adding a child, adding blocks above and below, a code fence and a page without a final newline, comparing the texts before and after each change
- [x] 1.2 Record each change's steps when Neovim's change arrives, and file them under the page version it draws; start the history over for a version from another editor, a newly opened buffer or a closed page, and keep at most 64 versions
- [x] 1.3 Add `follow` to the edit request and the block text request, follow the name before looking up the editor, and answer the block text request with the `line` and `version` it read

## 2. Plugin host

- [x] 2.1 In `host.mjs`, send names from older versions to the server with `follow`, and return the read name from `host.text`
- [x] 2.2 Add a plugin browser test: a palette command on two selected blocks sets a property on each

## 3. Docs and try

- [x] 3.1 Update `lsg/Ref/Plugin-Host-API` on names from older versions, and the Plugins row of the audit page if it names the limit
- [x] 3.2 Try a two-block command with `mise run nvim:try` on a copy of logseq-encode-garden
- [x] 3.3 Write the journal entry file and the Changelog bullet
