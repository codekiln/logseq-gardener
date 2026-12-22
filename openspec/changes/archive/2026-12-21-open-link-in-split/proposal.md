## Why

In Logseq Desktop, Shift-click on a link, or `mod+shift+o` with the cursor in it, opens the page in the right sidebar, so a person reads two pages side by side. In Neovim with lsg, Vim's `Ctrl-w ]` opens a linked page in a split above the current one through the language server, but no key opens it beside the current page, and `Ctrl-w ]` stops with `E429` on a page with no file. [Issue #1323 · Open the page or block under the cursor in a split, as Logseq's Shift-click opens it in the right sidebar](https://github.com/codekiln/logseq-gardener/issues/1323) asks for that key. The design gives the choice of key and mouse button.

## What Changes

- `\s`, a new key named `link_split`, and `:Lsg split` open the page or block of the link under the cursor in a new window to the right, with the cursor in it. A page with no file opens as a new buffer, as go to definition opens it.
- A Shift-click on a link, the new key `link_shift_click` on `<S-LeftMouse>`, does the same when the terminal passes Shift-click to Neovim.
- `\l`, the link menu, offers "Open it in a split beside this page" with its key.
- The Neovim guide, the cheat sheet and the Links and Pages audit page name the key.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for opening a link in a split.

## Impact

`lua/lsg/link.lua`, `lua/lsg/keys.lua`, `lua/lsg/commands.lua` and `lua/lsg/init.lua`; a new headless check, `tests/nvim/link_split.lua`, run by `mise run lsp:nvim-check`; and pages in `logseq-gardener-docs/`.

## Citations

- [Turn a Logseq feature into idiomatic LazyVim](https://github.com/codekiln/logseq-gardener/blob/main/.claude/rules/logseq-to-lazyvim.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
