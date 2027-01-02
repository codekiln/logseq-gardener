## Why

In Logseq 0.10.15 a person who opens a page that doesn't exist yet types into its empty block and keeps going: the text shows, and Enter starts the next block. The live view let one edit land in that block and then froze the page until the person saved in Neovim, because it could draw a page only for a file the prepared garden already had. A new page is where a person most often writes several blocks in a row, so the freeze stops the flow Logseq gives. The live view can already draw a prepared page from a buffer's text, and it can draw a page that new text names. Drawing a new file's page works the same way, as though its file had held nothing before, so the page needs no preparation until the save. The design's Context compares this with waiting for a save.

## What Changes

- The SDK's `PreviewSite` gains `render_unsaved_page(source, title, route, text, unsaved)`, which draws the page a file the prepared garden doesn't have yet makes from the file's unsaved text, at the empty page's route. It answers with the same bytes a preparation of the saved file serves, or says why the page must wait for the save, as `render_text_with` does.
- The live view draws an empty page's buffer from its text through that call. Each edit in the browser lands as on any page, and the page shows the text before the save. It says the text shows after the save only for the cases that need a preparation, such as page properties, a link to the page itself or a query.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: an empty page draws its buffer's text before the save, and keeps taking edits.
- `one-page-render`: `PreviewSite` draws the page of a file the prepared garden doesn't have yet from the file's text.

## Impact

- `crates/logseq-gardener-sdk/src/site/mod.rs`: the new call, and the render of an edited page accepts a page with no prepared file.
- `crates/logseq-gardener-lsp/src/features/live/site.rs`: an empty page's buffer draws through the new call.
- Tests in `crates/logseq-gardener-sdk/tests/one_page_render.rs` and `tests/lsp_live_view.rs`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
