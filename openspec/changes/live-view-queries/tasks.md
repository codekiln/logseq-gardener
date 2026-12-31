## 1. Render queries from new text

- [x] 1.1 Add `References::with_page` and `References::into_index` in `site/references.rs`, sharing the unchanging maps through `Rc`, and derive `Clone` for `ReferenceIndex`
- [x] 1.2 Add `Queries::pages_shown` and the `PageQueries` trait over `PageBoxes`
- [x] 1.3 In `render_edited`, build live query boxes for a page with its own query or today's journal with default queries, keep the copied index between renders of the same page, and pass the boxes to `page_body` through `EditedParts`
- [x] 1.4 Answer `PrepareAgain::Queries` only when the reference sections show a query, a live box belongs to another page, or another page's references copy a saved query of the page (`ReferenceIndex::listed_elsewhere`)

## 2. Tests and timing

- [x] 2.1 Replace the "query on the page" refusal in `tests/one_page_render.rs` with tests that match a fresh preparation: a typed task in results, a changed query, an advanced query, today's journal with default queries
- [x] 2.2 Test that a query in a reference section, an embed, or a block another page's references copy still answers `Queries`, and that renders on one prepared site reuse the copied index correctly
- [x] 2.3 Time a page with a query on a copy of logseq-encode-garden with `tests/live_timing.rs` and record the result in the design

## 3. Try it and document it

- [x] 3.1 Try the live view with `mise run nvim:try --garden <copy>` on a copy of logseq-encode-garden: type on a page with a query and on today's journal, and see the results follow
- [x] 3.2 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the "See a page as Logseq draws it" row on the Links and Pages audit page
- [x] 3.3 Write the journal entry file and the pull request's Changelog bullet
