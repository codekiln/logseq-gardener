## Why

The live view's block editor lets a person change one block at a time, but to reach the next block they must take a hand off the keyboard and click it ([Issue #2238](https://github.com/codekiln/logseq-gardener/issues/2238), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). In Logseq, `Up` on a block's first row and `Down` on its last row open the block above or below, so a Logseq user writes down a page without the mouse and expects the same here. The keys need no new request to Neovim: the editor already saves its text when the person leaves a block, so moving is that save followed by opening the next block's editor.

## What Changes

- In the live view's block editor, `Up` on the first row and `Down` on the last row save the block's text and open the editor of the block above or below that a fold doesn't hide, at the same column, as Logseq 0.10.15 does. With no block there, the caret goes to the start or the end of the text.
- With text selected, `Up` and `Down` collapse the selection to its start or end, as in Logseq.
- The How To for the live view, the audit row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement moves the block editor to the block above or below with `Up` and `Down`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`.
- A new browser check, `mise run live:editor-browser-test`, run in CI.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
