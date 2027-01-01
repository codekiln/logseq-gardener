## Why

A list copied from a web page reaches the clipboard as HTML, and its plain text usually has no `- ` markers, so the live view's block editor pastes it as one block ([Issue #2281](https://github.com/codekiln/logseq-gardener/issues/2281)). Logseq 0.10.15 converts the clipboard's HTML to Markdown first, so the list keeps its nesting and headings become blocks ([`paste.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/paste.cljs#L155-L168)). The browser already parses HTML, so it can convert the paste and reuse the block paste `lsg lsp` has, with no new Rust dependency. A converter in `lsg lsp` was the other option; the design compares the two.

## What Changes

- In the live view's block editor, a paste that carries HTML is converted to Markdown as Logseq's `html-parser/convert` converts it: lists, headings, paragraphs, emphasis, links, images, code and quotes. The Markdown then goes through the existing block paste, so a nested list or headings become blocks with their nesting, in one undo step in Neovim.
- Converted Markdown that makes no blocks, such as a bold phrase, goes in at the caret, as Logseq inserts it.
- A paste whose HTML converts to nothing, or holds a tag Logseq's converter refuses, keeps the plain-text paste.
- The live view's How-To, the book's live-view lesson, the outline-editing audit page and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement for pasting a web page's HTML in the block editor.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`.
- `.mise/tasks/live/editor-browser-test.py`.
- Docs: the live view's How-To, the book's live-view lesson and the Logseq-Desktop-in-Neovim outline-editing page.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
