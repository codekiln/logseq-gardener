## 1. Turn a selection into a link

- [x] 1.1 Add `tests/nvim/link_selection.lua`, run by `mise run lsp:nvim-check`, with checks for selected text, a selected URL, a selected page reference, no selection, a multibyte label, undo and a selection over two lines.
- [x] 1.2 Add `selection_to_link` to `lua/lsg/link.lua` and the subcommand `link` to `lua/lsg/commands.lua` and `plugin/lsg.lua`.
- [x] 1.3 Add the default key `link_selection`, `<localleader>l` in visual mode, in `lua/lsg/keys.lua` and `lua/lsg/init.lua`.
- [x] 1.4 Check in `tests/nvim/lazyvim.lua` that each default visual-mode key meets no LazyVim key.

## 2. Document the key

- [x] 2.1 Update the Write a link and Paste a URL rows of the External Links audit page and its Gaps and plans table, and open an issue for pasting a URL over selected text.
- [x] 2.2 Add the key to the Neovim Cheat Sheet.
- [x] 2.3 Add a journal entry in `logseq-gardener-docs/journals/2026_12_22.md`.
