## Why

Referencing a block is one of the most common things a person does in Logseq, and the live view now offers it with `((` ([Issue #2241](https://github.com/codekiln/logseq-gardener/issues/2241)). But choosing a block gives it a new `id::`, and the live view then stops drawing the page until `:w`, or draws the reference as a raw `((uuid))` when the `id::` sits in another page's unsaved buffer ([Issue #2263](https://github.com/codekiln/logseq-gardener/issues/2263)). Logseq 0.10.15 shows the referenced block's text at once, because it writes the id to its database and the reference reads the block from there. Preparing the whole garden again on every new id would also show the text, but takes far longer than a keystroke in a large garden. A new id that no other page refers to changes nothing else the prepared site holds, so one page can render with it alone. The design weighs the options.

## What Changes

- `PreviewSite::render_text` renders a page whose block ids changed, instead of answering `PrepareAgain::BlockIds`, unless an added id is one the prepared garden already holds or refers to.
- A new `PreviewSite::render_text_with` also takes the unsaved text of other pages, and a block reference or embed on the rendered page shows those pages' blocks from that text, so a reference to an `id::` that only another buffer holds shows the block.
- The live view renders each buffer's page with the other open buffers' text, and redraws a page when a buffer that holds a block it refers to changes.
- The `((` lesson of the user guide and the Logseq-Desktop-in-Neovim audit say the reference shows at once; the Changelog says so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `one-page-render`: `BlockIds` answers only for an added id the prepared garden holds or refers to, and a new requirement renders references and embeds from other pages' unsaved text.
- `live-web-view`: a new requirement draws a new block reference before any save.

## Impact

- `crates/logseq-gardener-sdk/src/site/mod.rs` and `crates/logseq-gardener-sdk/src/transclusion.rs`.
- `crates/logseq-gardener-lsp/src/features/live/site.rs`.
- Tests: `crates/logseq-gardener-sdk/tests/one_page_render.rs` and `tests/lsp_live_view.rs`.
- Docs: the user guide's lesson on block references, the audit row for block references, and a journal entry.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
