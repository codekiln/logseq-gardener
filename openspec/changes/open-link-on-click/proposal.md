## Why

In Logseq Desktop, a click on a link opens the page it names, and people who come from Logseq reach for the mouse to follow links. In Neovim with lsg, `gd` follows a link but a click only moves the cursor. codekiln asked for the click while reading the book in LazyVim, in [Issue #1206 · Open a linked page by clicking its link in Neovim](https://github.com/codekiln/logseq-gardener/issues/1206). The click must not take away what a click already does in Neovim: placing the cursor and selecting text by dragging. A plain click that opens only on a link and only when the button comes up keeps both, and it matches Logseq, so it was chosen over Ctrl-click, which Neovim already maps to the same jump and which macOS turns into a right-click, and over double-click, which selects a word. A modified click that keeps the current page visible is left to the split work in Issue #1323. The design gives the details.

## What Changes

- A click on a link, tag, page-valued property or block reference in a Logseq graph buffer, in normal mode, opens its target as go to definition does, so `Ctrl-o` comes back.
- The plugin sets the click as a new key, `link_click`, on `<LeftRelease>`, which `keys = { link_click = false }` turns off.
- A click on plain text or past the end of a line, a drag, and a click in a window with `'winfixbuf'` keep Neovim's own behaviour.
- The book's lesson on following links, the Neovim guide, the cheat sheet and the Links and Pages audit page name the click.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for opening a link by clicking it.

## Impact

`lua/lsg/link.lua`, `lua/lsg/keys.lua` and `lua/lsg/init.lua`; a new headless check, `tests/nvim/link_click.lua`, run by `mise run lsp:nvim-check`; and pages in `logseq-gardener-docs/`.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
