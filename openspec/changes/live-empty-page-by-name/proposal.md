## Why

A Logseq plugin that takes the person to a new page, such as one that starts today's meeting notes, calls `logseq.App.pushState('page', { name })` or `logseq.Editor.createPage(name)` with a name no page has yet. Logseq 0.10.15 shows the page empty, ready to type in ([page.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L405-L460)). In the live view the same calls do nothing in the browser: `host.openPage` warns and stays, and `host.createPage` without properties opens the page in Neovim while the browser stays. [Issue #2559](https://github.com/codekiln/logseq-gardener/issues/2559) asks for the empty page, a step of [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306).

## What Changes

- The live view draws an empty page for a name no page has: the title, one empty block with Logseq's "Click here to edit..." hint, at the address the page's file will have once saved. It already drew an empty journal; this covers every name, and gives the empty journal the same empty block.
- `host.openPage`, `host.pushState` and `host.replaceState` go to that empty page for a name no page has, and Neovim opens the page's file, unwritten, while following is on.
- `host.createPage` without properties takes the browser to the empty page too.
- While a Neovim buffer holds the empty page's file, typing in the empty block writes the buffer. Saving the buffer gives the page its file, at the same address.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-plugin-host`: `Opening a page from a plugin` goes to an empty page for a name no page has; `Making a page from a plugin` takes the browser to the new page without properties.
- `live-web-view`: adds `An empty page for a name no page has`; `Go to the next, previous or tomorrow's journal with Logseq's keys` draws its empty journal with that requirement.

## Impact

- `crates/logseq-gardener-sdk/src/site/mod.rs`: `PreviewSite::render_empty_page` draws any title, where `render_empty_journal` drew only journals.
- `crates/logseq-gardener-lsp/src/features/live/`: `mod.rs` (the address of a name no page has), `site.rs` (the empty page, its file and its buffer), `http.rs` (the renamed message).
- Tests: `tests/lsp_live_view.rs`, `.mise/tasks/live/open-page-browser-test.py`.
- Docs: `lsg/Ref/Plugin-Host-API`, and the Logseq Desktop in Neovim audit where it names the empty page.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
