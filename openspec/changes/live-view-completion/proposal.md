## Why

In the live view's block editor, linking a page means typing its name exactly: the editor is a plain text box with no menu ([Issue #2239](https://github.com/codekiln/logseq-gardener/issues/2239), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Logseq opens a menu of page names after `[[` and `#`, and of properties after `::`, and Neovim's completion already offers the same names from `lsg lsp`, so the browser is the one place a person has to remember them.

## What Changes

- Typing `[[`, `#` or a property's `::` in the block editor opens a menu under the caret with the page names, tags, property keys and property values that Neovim's completion offers at the same place, in the same order.
- `Up` and `Down` move in the menu, `Enter` writes the choice into the editor, and `Escape` closes the menu and leaves the editor open.
- A new live view request, `/_lsg/live/complete`, asks `lsg lsp` for the items with the editor's unsaved text and caret.
- The How To for the live view, the audit row and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement completes page names, tags and properties in the block editor.

## Impact

- `crates/logseq-gardener-lsp/src/features/completion.rs`: the completion code takes any text and offset, so the live view runs it too.
- `crates/logseq-gardener-lsp/src/features/live/` (`http.rs`, `mod.rs`, `blocks.rs`, `live.js`, `live.css`).
- `tests/lsp_live_view.rs`.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.
