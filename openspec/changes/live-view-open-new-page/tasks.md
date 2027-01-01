## 1. Render

- [x] 1.1 Add mentions of one new title to a copy of `ReferenceIndex`, and `References::with_new_pages`, which adds the page's title, mentions and single unlinked-mentions file
- [x] 1.2 Add `PreviewSite::render_new_page`, drawn in `render_edited` with `reference_body`'s parts and the copy of the page names, answering nothing in the cases the spec lists

## 2. Live view

- [x] 2.1 In the site thread, answer a route the prepared site lacks and its visit from the open buffers
- [x] 2.2 Redraw the new pages the browsers show when a buffer changes

## 3. Tests

- [x] 3.1 One-page-render tests that compare a new link's, a namespace name's and a journal date's new page with a fresh preparation, and that a route the text doesn't give answers nothing
- [x] 3.2 A live-view test that a new link's route answers the page and a visit opens the file Logseq would create

## 4. Docs

- [x] 4.1 Update the How-To on seeing a page live in a browser and the Links and Pages audit page
- [x] 4.2 Write the journal entry file and the pull request's Changelog bullet

## 5. Try

- [x] 5.1 Try a click on a new link with `mise run nvim:try --garden` on a copy of logseq-encode-garden, and record what it showed
