## 1. One-page render

- [x] 1.1 Add `ReferenceTargets::replace_page` to the SDK's `transclusion.rs`, with unit tests for added, removed and duplicate ids
- [x] 1.2 In `render_edited`, answer `BlockIds` only for an added id the prepared garden holds or refers to, and replace the page's targets instead of moving them
- [x] 1.3 Add `PreviewSite::render_text_with` and overlay the unsaved pages' targets and embed documents
- [x] 1.4 Update `one_page_render.rs`: new and removed ids render and match a fresh preparation; colliding ids answer `BlockIds`; a reference and an embed to another page's unsaved id match a fresh preparation with both texts

## 2. Live view

- [x] 2.1 Render buffer pages with `render_text_with` and the other open buffers
- [x] 2.2 Redraw other shown buffer pages that refer to an id of the changed buffer, and skip an update that changes nothing
- [x] 2.3 Add `lsp_live_view.rs` tests: a same-page `((` reference draws without a notice; a reference to another open buffer's new id draws its text, and redraws when that block changes

## 3. Docs and try-out

- [x] 3.1 Try it with `mise run nvim:try --garden <copy of logseq-encode-garden>`
- [x] 3.2 Update the user guide where it covers `((` in the live view, and the audit row for block references
- [x] 3.3 Add the journal entry file and the Changelog bullet
