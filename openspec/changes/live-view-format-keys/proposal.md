## Why

A person who learned Logseq bolds a word with `Mod+B`, and the live view's block editor ignores the key ([Issue #2269](https://github.com/codekiln/logseq-gardener/issues/2269), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Logseq 0.10.15 has five formatting keys: bold, italics, highlight, strikethrough and link. Each one changes only the text being edited, so the browser can do the same in its text box, and the text reaches Neovim when the person leaves the block, as any typing does.

## What Changes

- In the live view's block editor, `Mod+B`, `Mod+I`, `Mod+Shift+H` and `Mod+Shift+S` wrap the selection in `**`, `*`, `==` or `~~`, or write the empty markers around the caret, as Logseq 0.10.15 does. Pressing the key again on wrapped text removes the markers.
- `Mod+L` writes a Markdown link: `[text]()` around a selection, with the caret where the URL goes; `[](url)` around a selected URL, with the caret where the label goes; and `[]()` with no selection.
- The How To for the live view, the audit rows and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement formats text with Logseq's `Mod` keys in the block editor.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js`.
- A new browser check, `mise run live:format-browser-test`, run in CI.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
