## 1. Paste a URL over a selection

- [x] 1.1 Add `tests/nvim/paste_link.lua`, run by `mise run lsp:nvim-check`, with checks for a URL over text, text over a URL, the terminal's paste, a URL over a URL, a URL inside a link, ordinary text, undo and a visual `p` mapping of another plugin.
- [x] 1.2 Add the paste rule and the `p` and `P` handlers to `lua/lsg/link.lua`, and the `vim.paste` wrapper, credited to markdown.nvim.
- [x] 1.3 Add the default keys `paste` and `paste_before` and the option `paste_link` in `lua/lsg/keys.lua` and `lua/lsg/init.lua`, with key pages `lsg/Keymap/p` and `lsg/Keymap/Shift-p` for `:help lsg-keys`.

## 2. Document the paste

- [x] 2.1 Update the Paste a URL row of the External Links audit page and its Gaps and plans table.
- [x] 2.2 Add the paste to the links lesson of the LazyVim Logseq book and to the Neovim Cheat Sheet.
- [x] 2.3 Add a journal entry in `logseq-gardener-docs/journals/2026_12_28.md`.
