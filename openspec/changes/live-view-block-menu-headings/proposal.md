## Why

In Logseq, a person turns a block into a heading from the row of heading buttons at the top of the block's right-click menu. The live view's block menu ([PR #2349](https://github.com/codekiln/logseq-gardener/pull/2349)) has no such row, so a person in the browser has to type the `#` marks or the `heading:: true` property by hand. [Issue #2372](https://github.com/codekiln/logseq-gardener/issues/2372) asks for the row. It is the first part of [Issue #2350](https://github.com/codekiln/logseq-gardener/issues/2350), because `lsg lsp` can already set a heading for Neovim and the site already draws one.

## What Changes

- The live view's block menu and selection menu open with Logseq 0.10.15's row of heading buttons: `H1` to `H6`, Auto heading and Remove heading.
- In the block menu, the button for the heading the block has is turned off, as in Logseq.
- The edit request takes a new action, `heading`, that sets the heading of the request's block and of each other selected block in one edit, as `lsg.setHeading` sets it for a range in Neovim.
- The How To for the live view, the audit's block menu row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement adds the heading row to the block menus, and the edit request takes the `heading` action.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `live.js` and `live.css` draw the row; `http.rs` and `mod.rs` take the `heading` action.
- `crates/logseq-gardener-sdk/src/index/headings.rs`: the heading edits for a list of block starts over a page's text, beside the range version Neovim uses.
- Tests: unit tests, `tests/lsp_live_view.rs`, and the block menu's browser check.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
