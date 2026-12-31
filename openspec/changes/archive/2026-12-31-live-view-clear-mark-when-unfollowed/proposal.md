## Why

With following on, the live web view marks the block under Neovim's cursor in the browser. When the person turns following off, the browser keeps that mark, though Neovim's cursor has moved on, so the page points at a block the person left. The How To already promises that with following off "the browser also stops marking and scrolling" ([issue #2248](https://github.com/codekiln/logseq-gardener/issues/2248)). The view already forgets the remembered lines at that moment for browsers that open later; the browsers already showing a page never hear of it. Logseq 0.10.15 marks a block with `block-highlight` only when it scrolls the person to that block ([`ui.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/ui.cljs#L94-L108)), so the mark always means where the person is.

## What Changes

- When following goes off, or another Neovim takes over the view, `lsg lsp` sends every browser of the view an update whose `cursor` is `null`.
- On that update the browser takes the `block-highlight` mark off and marks nothing until Neovim sends a line again.
- Turning following back on marks the current block and scrolls to it, even when it is the block marked before.
- Lesson 11 of the LazyVim Logseq book and the How To describe the mark going away.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: the requirement `Keep the block under Neovim's cursor in view` says that turning following off removes the mark in each browser.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/site.rs` sends the `null` cursor; `live.js` clears the mark.
- `tests/lsp_live_view.rs` and `tests/live-view.test.cjs`.
- `logseq-gardener-docs/pages/` lesson 11 and `lsg___How-To___See-a-Page-Live-in-a-Browser.md`.
- No change to the Neovim plugin: it already sends `lsg.liveCursor` with no arguments when following goes off.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
