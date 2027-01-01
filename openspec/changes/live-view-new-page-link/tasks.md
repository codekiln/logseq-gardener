## 1. Render

- [x] 1.1 Add `TakenRoutes` beside `place_reference_only` in `publication.rs`, giving a new reference-only page its route or refusing one that would move another page
- [x] 1.2 Add `PageNameIndex::remove_generated`
- [x] 1.3 In `render_edited`, collect the added names no page answers to, check them against other files, withheld pages, the page's own title and queries, and draw the page with a copy of the page names that holds the new pages, kept between renders of the same page
- [x] 1.4 Draw an edited page in `page_body` with `EditedParts::names`

## 2. Tests

- [x] 2.1 One-page-render tests that compare a new link, tag, property value, property key, namespace name, journal date, two spellings and two new pages with a fresh preparation
- [x] 2.2 A test that renders a new name one keystroke at a time on one prepared site
- [x] 2.3 Tests for each case that still waits: a reserved address, a respelled folder, a name under the page's own title or a slash alias, and a page whose query lists pages
- [x] 2.4 A test that today's journal with default queries, and a page whose query lists a block that links the new page, match a fresh preparation

## 3. Docs

- [x] 3.1 Update the How-To on seeing a page live in a browser, which lists the changes that wait for a save
- [x] 3.2 Update the live view's row in the Logseq Desktop in Neovim audit
- [x] 3.3 Write the journal entry file and the pull request's Changelog bullet

## 4. Try

- [x] 4.1 Try a new link with `mise run nvim:try --garden` on a copy of logseq-encode-garden, and record what it showed
