## Why

In Logseq 0.10.15, the export dialog that Copy / Export as.. opens from a block's right-click menu has a fourth format, PNG: a picture of the block as the page draws it, which a person pastes into a chat, a slide or an email. The live view's export dialog ([PR #2405](https://github.com/codekiln/logseq-gardener/pull/2405)) has Text, OPML and HTML only. [Issue #2408](https://github.com/codekiln/logseq-gardener/issues/2408) asks for PNG, as part of [Issue #2350](https://github.com/codekiln/logseq-gardener/issues/2350).

## What Changes

- When Copy / Export as.. opens from a block's bullet menu, the export dialog gets Logseq's PNG button after HTML. The selection menu's dialog leaves it out, as Logseq's does.
- PNG shows a preview of the block and its children as the page draws them, on the page's background, with Logseq's transparent background checkbox.
- Copy to clipboard puts the image on the clipboard, and Save to file saves a `.png` file.
- The How To for the live view, the audit's block menu row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement adds PNG to the export dialog.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/live.js` and `live.css`: the PNG button, the preview and the drawing.
- Tests: the block menu's browser check.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
