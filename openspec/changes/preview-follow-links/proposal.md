## Why

codekiln asked for a preview where they "click a link on that page and go to the next page" ([Epic #1319 · Live preview of the current page in a browser](https://github.com/codekiln/logseq-gardener/issues/1319), milestone 2). The preview serves only pages that have a file, so a click on a link to a namespace parent, a page that only links name, a journal nobody wrote, All pages, the journals feed or the graph view ends at a notice. Logseq shows a page for each of those names, and so does the published site. The preview could publish the whole site into memory at each change, or render each of these pages when the browser asks, as it already renders a page with a file. Rendering on request keeps a save as fast as it is now, so this change takes that option. The design's Context compares the options and gives the measurements.

## What Changes

- `lsg preview` serves every page `lsg publish --include-all --journals --readable-urls` writes a link to: namespace pages with no file, pages that only links, tags or property values name, journals without a file, All pages with its list data, the journals feed, the home page and the graph view with its data files.
- Each of these pages is rendered the first time the browser asks for it, with the code `lsg publish` uses. The graph is laid out the first time the graph view or a page's graph is asked for.
- The notice for an address with no page no longer lists kinds of pages the preview leaves out.
- `lsg publish` writes the same files as before.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-page-preview`: the preview serves pages that have no file, All pages, the journals feed, the home page and the graph view, where it served only pages with a file.

## Impact

- `crates/logseq-gardener-sdk/src/site/`: the bodies of the publisher's namespace-page and reference-only-page steps, the All pages list and the start of the graph become code that publishing and the preview both call, and the journals feed can name the journals of one of its pages.
- `src/preview.rs`: the notice for an address with no page.
- `tests/preview.rs`: the preview's pages compared with the published files.
- Docs: `lsg/How-To/Preview-a-Page-in-a-Browser`, the Links and pages audit page, the `\v` keymap page and the CLI help.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
