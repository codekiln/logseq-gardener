## 1. Per-page helpers

- [x] 1.1 Add a way to compute one document's source anchors from its own references, beside `References::source_anchors`
- [x] 1.2 Add a way to move one page's block targets to their new positions in a copy of `ReferenceTargets`
- [x] 1.3 Add a way to compute one document's search anchors

## 2. The render

- [x] 2.1 Let the page body closure take the edited document's property view, targets, documents map and anchors
- [x] 2.2 Add `PreviewSite::render_text` and `PrepareAgain` with its reasons, and run the checks the design lists
- [x] 2.3 Register the files the rendered page names, so `get` serves them

## 3. Tests

- [x] 3.1 Compare `render_text` with a fresh preparation for the scenarios that render
- [x] 3.2 Test each `PrepareAgain` reason the spec names
- [x] 3.3 Check that `lsg build`, `lsg publish` and `lsg preview` tests pass unchanged

## 4. Measure and document

- [x] 4.1 Extend `experiments/live-web-view/src/bin/measure.rs` to time `render_text` and compare it with a fresh preparation
- [x] 4.2 Run it on a copy of logseq-encode-garden and record the timings on `lsg/Live-Web-View-Prototype`
- [x] 4.3 Add today's journal entry in `logseq-gardener-docs/journals/`
