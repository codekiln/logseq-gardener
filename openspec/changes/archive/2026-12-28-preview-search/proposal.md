## Why

A published page has a search box; a previewed page has none, so a person checking their garden in `lsg preview` must switch to the editor to find a page or a block ([Issue #1563 · Preview: search the garden from a previewed page](https://github.com/codekiln/logseq-gardener/issues/1563), part of [Epic #1319 · Live preview of the current page in a browser](https://github.com/codekiln/logseq-gardener/issues/1319)). The search files are built from every page, and the preview renders a page only when it is asked for. The results could come from the publisher's search files, built the first time a page asks, or from the index `lsg lsp` keeps. The publisher's files make the preview's search the published site's search, with no second engine, so this change takes that option. On the encode garden the first search waits about 2.5 s and each preparation takes about 0.35 s longer; the design's Context gives the measurements.

## What Changes

- Every page `lsg preview` serves carries the published site's search button and Cmd/Ctrl+K dialog.
- The preview builds the search files on their own thread the first time a page asks for one, and keeps them until the garden is prepared again. Other pages answer meanwhile.
- The preview's pages match the files `lsg publish --search` writes, with the block anchors search results lead to.
- `lsg publish` writes the same files as before.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-page-preview`: the preview serves search, where it left search out.

## Impact

- `crates/logseq-gardener-sdk/src/site/`: the search loader that publishing adds to each page becomes code that publishing and the preview share; the preview builds the search files on first request.
- `src/preview.rs`: the preview asks for search.
- `tests/preview.rs`: the preview's pages and search files compared with `lsg publish --search`.
- Docs: `lsg/How-To/Preview-a-Page-in-a-Browser`, `lsg/Ref/Search-Dialog` and the Links and pages audit page.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
