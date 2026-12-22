## 1. Select a block as a text object

- [x] 1.1 Add `tests/nvim/block_object.lua`, run by `mise run lsp:nvim-check`, with checks for `yaO`, `yiO`, `daO`, `3daO`, `diO` with its undo and `.`, `vaO`, `ciO`, and `daO` above the first block.
- [x] 1.2 Add `select_block` to `lua/lsg/outline.lua`, with the lift of the children after `diO`.
- [x] 1.3 Add the default keys `iO` and `aO` in `lua/lsg/keys.lua` and `lua/lsg/init.lua`.
- [x] 1.4 Check in `tests/nvim/lazyvim.lua` that mini.ai defines no `O` object and that `daO` works beside mini.ai.

## 2. Document the keys

- [x] 2.1 Add a row to the Outline Editing audit page and delete the gap's row.
- [x] 2.2 Add the keys to the Neovim Cheat Sheet and `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`.
- [x] 2.3 Add `aO` and `iO` to lesson 05 of the book and to its Covers line in the book's plan.
- [x] 2.4 Add a journal entry in `logseq-gardener-docs/journals/2026_12_22.md`.
