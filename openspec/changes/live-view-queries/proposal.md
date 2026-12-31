## Why

The live web view draws the page Neovim is editing in a browser as the person types. Today's journal is the page codekiln writes in most, and in a garden with default queries the view waits for a save on every keystroke there, as it does on any page that shows a query. Logseq 0.10.15 re-runs a query whenever the blocks it reads change, so its results follow the typing. A query reads the whole garden, so a live render must run it against the garden with the page's new text, which costs more than drawing one page. On a copy of logseq-encode-garden, about eleven thousand pages, a keystroke on a page with a query took about 70 ms on 2026-12-31, where a far longer page without one took 17 ms; the design's Context has the measurement and the options weighed. [Issue #2165](https://github.com/codekiln/logseq-gardener/issues/2165) asks for the change.

## What Changes

- `render_text` draws a page that shows a query, and today's journal with its default queries, from the new text. The page's own queries run against the garden's references with the page's new text in place of its file's, so their results list what the person just typed.
- `render_text` keeps answering `PrepareAgain::Queries` when the page shows a query whose box belongs to another page: one in a block the page's Linked or Unlinked References copy, or one an embed shows.
- The live view keeps its copy of the garden's references between keystrokes on the same page, so each keystroke reads only that page again.
- The How-To for the live view and the audit row for seeing a page as Logseq draws it say that queries follow your typing.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `one-page-render`: `render_text` runs the page's own queries against the new text, `Queries` covers only another page's query box, and the timing requirement allows for the garden-wide query run.
- `live-web-view`: a page with a query, and today's journal with default queries, redraw with new query results as the person types.

## Impact

- `crates/logseq-gardener-sdk/src/site/mod.rs`: `render_edited` and `page_body`.
- `crates/logseq-gardener-sdk/src/site/references.rs` and `src/references.rs`: a copy of the references with one page's text replaced.
- `crates/logseq-gardener-sdk/src/site/queries.rs`: which pages a query run numbered boxes for.
- Docs: [lsg/How-To/See-a-Page-Live-in-a-Browser](https://codekiln.github.io/logseq-gardener/lsg/How-To/See-a-Page-Live-in-a-Browser/) and the Links and Pages page of the Logseq Desktop in Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
