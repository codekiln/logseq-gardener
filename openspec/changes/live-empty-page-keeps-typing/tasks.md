## 1. Render

- [x] 1.1 Add `PreviewSite::render_unsaved_page`, running the edited-page render with an empty document for the new file
- [x] 1.2 Wait for the save on a name for the page itself and on a query
- [x] 1.3 Test that the render matches a fresh preparation for a page, a journal and a link to a new page, and that the waiting cases answer their reasons

## 2. Live view

- [x] 2.1 Draw an empty page's non-empty buffer through `render_unsaved_page`, with the buffer's version, so edits keep landing
- [x] 2.2 Extend the live view test to type twice before the save and check the saved page's address

## 3. Docs

- [x] 3.1 Update the Logseq Desktop in Neovim page, the journal entry and the changelog
