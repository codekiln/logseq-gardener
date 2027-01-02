## 1. Server

- [x] 1.1 Add `live/rename.rs`: check a new name (`same`, `rename`, `merge` or a refusal) and run the rename through the editor that holds the page, with the plan `textDocument/rename` uses
- [x] 1.2 Add `POST /_lsg/live/rename` to `http.rs`, and answer the browser with the new page's address once the editor answers `workspace/applyEdit`
- [x] 1.3 Say in the page state whether the page is a journal
- [x] 1.4 Test the check, the rename, the merge and a refusal in `tests/lsp_live_view.rs`

## 2. Live view

- [x] 2.1 Make the title an input on a click, with Logseq's questions in Delete page's dialog, and go to the renamed page after Yes
- [x] 2.2 Add `.mise/tasks/live/rename-browser-test.py`: rename, merge, same name, empty name, Cancel, Escape, a journal

## 3. Docs

- [x] 3.1 Update the rename row on the Links and Pages audit page and the How To for the live view
- [x] 3.2 Add a journal entry file and the pull request's `## Changelog`
