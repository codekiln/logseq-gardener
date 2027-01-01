## Why

In Logseq, a person copies blocks into another app, such as an email or an outliner, with Copy / Export as.. in the block's right-click menu: a dialog shows the blocks as plain text, OPML or HTML, with options such as leaving out `[[ ]]` or properties, and a button copies the result. The live view's block menus ([PR #2349](https://github.com/codekiln/logseq-gardener/pull/2349)) have no such item, so a person in the browser can copy only the Markdown outline. [Issue #2375](https://github.com/codekiln/logseq-gardener/issues/2375) asks for it, as part of [Issue #2350](https://github.com/codekiln/logseq-gardener/issues/2350).

## What Changes

- The live view's block menu and selection menu get Logseq 0.10.15's Copy / Export as.. item, in Logseq's place in each menu.
- The item opens Logseq's export dialog for the selected blocks: Text, OPML and HTML buttons, the result in a read-only text box, Logseq's options for each format, and Copy to clipboard and Save to file buttons.
- `lsg lsp` gets a new request, `/_lsg/live/export`, that answers with the selected blocks in the chosen format, built as Logseq's exporters build it, with block references and embeds replaced by the text they show.
- The SDK gets the exporters, a Rust port of Logseq's `frontend.handler.export` text, OPML and HTML code over the parser `lsg` already uses.
- The How To for the live view, the audit's block menu row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement adds Copy / Export as.. to the block menus and the export request behind it.

## Impact

- `crates/logseq-gardener-sdk/src/block_export.rs` (new): the exporters, with unit tests.
- `crates/logseq-gardener-sdk/src/index/`: the text of a block and of a page, for references and embeds.
- `crates/logseq-gardener-lsp/src/features/live/`: `http.rs` and `mod.rs` answer the export request; `live.js` and `live.css` draw the item and the dialog.
- Tests: unit tests, `tests/lsp_live_view.rs`, and the block menu's browser check.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
