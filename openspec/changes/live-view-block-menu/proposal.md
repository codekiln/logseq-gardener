## Why

A Logseq user right-clicks a block's bullet to copy a reference to the block, cut it, make it a flashcard or fold everything under it ([Issue #2331](https://github.com/codekiln/logseq-gardener/issues/2331), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). In the live view, a right-click shows the browser's own menu, so each of these actions needs a key the person has to know, or a trip back to Neovim. Copying a block reference has no key in the browser at all. The menu also has to exist before a plugin can add items to it, which [Issue #2332](https://github.com/codekiln/logseq-gardener/issues/2332) asks for next. Each item reuses an edit the view already makes, so the menu adds little new code. Logseq's menu also holds colors, headings, templates and an export dialog; the design says why those wait.

## What Changes

- A right-click on a block's bullet in the live view selects the block and opens Logseq 0.10.15's block menu: Open in sidebar, Copy block ref, Copy block embed, Cut, Delete, Make a Flashcard, Toggle number list, Expand all and Collapse all, in Logseq's order and with Logseq's labels.
- A right-click while blocks are selected opens Logseq's menu for the selection: Cut, Delete, Copy, Copy block ref, Copy block embed, Make a Flashcard, Toggle number list, Rotate the TODO state, Expand all and Collapse all.
- The menu shows each item's key where the view has one, such as `Mod+X` for Cut. `Up`, `Down` and `Enter` choose an item, and `Escape` or a click elsewhere closes the menu.
- The edit request takes new actions on the block and the other selected blocks: `reference`, `references` and `embeds` write an `id::` line on each block that has none and answer with the text Logseq copies; `number-list` turns the numbered list on or off as `t n` does; `card` adds `#card` to each block that isn't a card yet.
- The browser's script keeps the menu's items in one list, so a plugin can add to it later.
- The How To for the live view, the audit's rows for the block menu and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement opens Logseq's block menu on a right-click, and the edit request takes the actions the menu sends.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: `live.js` and `live.css` draw the menu; `http.rs` and `mod.rs` take the new actions; `blocks.rs` adds `#card`.
- `crates/logseq-gardener-sdk/src/index/`: references and number lists for a list of blocks, beside the range versions Neovim uses.
- Tests: unit tests, `tests/lsp_live_view.rs`, and a browser check, `mise run live:block-menu-browser-test`, run in CI.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
