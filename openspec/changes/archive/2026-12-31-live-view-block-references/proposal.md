## Why

In the live view's block editor, referencing a block means copying its id from Neovim, and a block without an `id::` can't be referenced from the browser at all ([Issue #2241](https://github.com/codekiln/logseq-gardener/issues/2241), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). Logseq opens a block search after `((`, and Neovim's completion already offers the same blocks from `lsg lsp`, so the browser is the one place a person can't search for a block.

## What Changes

- Typing `((` and some words in the block editor opens the completion menu that [Issue #2239](https://github.com/codekiln/logseq-gardener/issues/2239) added, with the blocks Neovim's completion offers at the same place, in the same order.
- Beside the menu, a panel shows the selected block's whole text, as blink.cmp shows an item's documentation in Neovim.
- Choosing a block writes `((uuid))` into the editor.
- When the chosen block has no `id::`, `lsg lsp` writes one into its page when the person leaves the block, the same way `lsg.writeBlockId` writes it from Neovim, so the reference keeps working.
- The How To for the live view, the audit row, the book's lesson on the live view and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement completes block references in the block editor and writes the chosen block's `id::`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/` (`complete.rs`, `http.rs`, `mod.rs`, `live.js`, `live.css`).
- `crates/logseq-gardener-lsp/src/features/commands.rs`: the id-only part of `lsg.writeBlockId` is callable from the live view.
- `tests/lsp_live_view.rs`.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser`, the Logseq-Desktop-in-Neovim audit and lesson 11 of the LazyVim Logseq book.
