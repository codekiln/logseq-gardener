## Why

In Logseq, a person colors a block from the row of color swatches at the top of the block's right-click menu, and Logseq draws the color behind the block's text. `lsg`'s site draws no block color today, so a block that Logseq shows in yellow looks plain on the site and in the live view, and the live view's block menu ([PR #2349](https://github.com/codekiln/logseq-gardener/pull/2349)) has no way to set one. [Issue #2373](https://github.com/codekiln/logseq-gardener/issues/2373) asks for both, as part of [Issue #2350](https://github.com/codekiln/logseq-gardener/issues/2350).

## What Changes

- The site draws a block's `background-color::` behind the block's first line, as Logseq 0.10.15 draws it: one of Logseq's built-in colors by its highlight color, any other value as written, in white text. The live view uses the same renderer, so it draws the color too.
- The live view's block menu and selection menu get Logseq's row of color swatches and a Remove background button, above the heading row.
- The edit request takes a new action, `background-color`, that writes or removes `background-color::` on the request's block and each other selected block in one edit.
- The How To for the live view describes the color row, and the audit's block menu row lists it as built.

## Capabilities

### New Capabilities

### Modified Capabilities

- `published-page-outline`: a new requirement draws a block's background color.
- `live-web-view`: a new requirement adds the color row to the block menus, and the edit request takes the `background-color` action.

## Impact

- `crates/logseq-gardener-sdk/src/outline.rs` and `site/render.rs`, `site/outline.css`: read the property and draw the color.
- `crates/logseq-gardener-lsp/src/features/live/`: `live.js` and `live.css` draw the row; `http.rs`, `mod.rs` and `blocks.rs` take the `background-color` action.
- Tests: unit tests, `tests/lsp_live_view.rs`, and the block menu's browser check.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
