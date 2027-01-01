## Why

A link to a page that doesn't exist yet is one of the most common things a person writes in a journal. Logseq 0.10.15 makes the page the moment a block names it, with no file, and draws the link at once ([Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)). The live view instead stops drawing the page and waits for a save, because a new page could change other pages that the prepared site already rendered.

Most new names change nothing else: the new page's address is free, and no other file spells its title. The view can draw those at once and keep waiting only for the rare name that could move another page's address or take its spelling from another file. The closer alternative, preparing the whole garden again on each keystroke, costs time that grows with the garden. The design's Context lists what a new page can change and which of those cases still wait.

## What Changes

- The live view draws a link, tag or page-valued property that names a page new to the garden as a link at once, before the page is saved, at the address a save would give the page.
- A new name still waits for a save when its page could move another page or take its title's spelling from another file, when it sits under the page's own title, or when a query on the page lists pages. Today's journal with the garden's default queries draws the new link at once.
- The How-To on seeing a page live, the audit row for the live view and the changelog say that new links draw as you type.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `one-page-render`: `render_text` draws a page name new to the garden as a page with no file instead of answering `PageNames`, in the cases the design lists.
- `live-web-view`: the scenario that showed a new link waiting for a save now shows it drawn at once, and a new alias is the example of a change that waits.

## Impact

- `crates/logseq-gardener-sdk/src/site/mod.rs`: the page-name check in `render_edited` and the names `page_body` draws an edited page with.
- `crates/logseq-gardener-sdk/src/publication.rs`: a helper that gives a new reference-only page the route a fresh preparation gives it.
- `crates/logseq-gardener-sdk/src/page_names.rs`: `PageNameIndex::remove_generated`.
- `logseq-gardener-docs/pages/lsg___How-To___See-a-Page-Live-in-a-Browser.md` and the Logseq Desktop in Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
