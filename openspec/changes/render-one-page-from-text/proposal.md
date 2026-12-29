## Why

A live web view has to redraw the page you are editing after each keystroke, from the text in your editor, before you save. The live web view prototype measured `lsg`'s renderer at about 4 ms for the largest page of logseq-encode-garden, but only after preparing the whole site from disk, which took 4.6 s ([Issue #1313](https://github.com/codekiln/logseq-gardener/issues/1313)). Preparation reads files, so it never sees unsaved text either. Three options were close: rebuild the site from the language server's index, make every preparation step update one page in place, or keep one preparation and render the edited page against it, preparing again only when the edit changes what other pages depend on. The last gives the speed for ordinary typing with the least new code, and output stays the same as publishing; its cost is that some edits, such as a new page link, still need a full preparation. The design's Context compares the options.

## What Changes

- The SDK's prepared preview site gains a way to render one of its pages from new text, such as an editor buffer that has not been saved, without preparing the site again. The answer is the HTML that preparing the garden with that text would serve for the page.
- When the edit changes something that the prepared site or other pages depend on, such as the page's title or aliases, a link to a page the garden does not have, its block ids, a block in its references that shows its text, a query on the page, flashcards or a plugin's output for the page, the SDK says the garden must be prepared again and why, instead of rendering a page that would differ from publishing.
- Tests compare the fast render with a fresh preparation of the edited garden, and the live web view prototype's timing program measures the speed-up on a copy of logseq-encode-garden.
- `lsg build`, `lsg publish` and `lsg preview` keep their output and behaviour.

## Capabilities

### New Capabilities

- `one-page-render`: rendering one page of a prepared preview site from new text, the edits that need a new preparation, and the speed of the render.

### Modified Capabilities

None.

## Impact

- `crates/logseq-gardener-sdk/src/site/mod.rs`: the preview branch of `build_site` and `PreviewSite` gain the one-page render; the page body closure takes the per-page parts it reads from the edited document.
- `crates/logseq-gardener-sdk/src/site/references.rs`, `transclusion.rs`, `site/search.rs`: per-page helpers for source anchors, block targets and search anchors of one document.
- `crates/logseq-gardener-sdk/tests/site.rs`: tests that compare the render with a fresh preparation.
- `experiments/live-web-view/src/bin/measure.rs`: times the one-page render on a real garden.
- `logseq-gardener-docs/pages/lsg___Live-Web-View-Prototype.md`: the new timings.
- No new dependency. No change to the command-line interface or the published files.

## Citations

- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
