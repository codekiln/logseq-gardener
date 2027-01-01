## Why

In Logseq, `Mod+Shift+A` (Command on macOS, Control elsewhere) selects every block on the page, so a person can delete, indent, move, copy or cut the whole page's outline at once ([Issue #2330](https://github.com/codekiln/logseq-gardener/issues/2330), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). The live view already selects blocks and acts on the selection, but the only ways to select many blocks are Shift+Up or Down one block at a time and Shift+click. Every selection key already works on any list of blocks, so the new key only has to fill the list.

## What Changes

- In the live view, `Mod+Shift+A` selects every block of the page's own outline that the person can see, in page order. Blocks inside a collapsed block stay unselected, as in Logseq.
- The key works in the block editor, which first sends its text as Escape does, and outside every text field, with or without a selection.
- The How To for the live view, the block selection row of the Logseq-Desktop-in-Neovim audit and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement selects every shown block with `Mod+Shift+A`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`: the key, in the block editor and in the document's key handler. No server change.
- The browser check `mise run live:select-browser-test`, which CI already runs.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit page that lists block selection.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
