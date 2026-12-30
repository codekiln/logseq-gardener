## 1. Plugin

- [x] 1.1 Add `lua/lsg/keymap.lua`, whose `set` starts each description with `Logseq `
- [x] 1.2 Set every keymap in `lua/lsg/` through `lsg.keymap.set`, and pass a `Logseq ` description to each `Snacks.toggle` key
- [x] 1.3 Drop the second Logseq from descriptions that named it, such as `Next Logseq link`

## 2. Tests

- [x] 2.1 Expect the `Logseq ` start in the tests that compare a description
- [x] 2.2 In `tests/nvim/defaults.lua`, fail when a buffer-local keymap of a Logseq graph buffer lacks the start, or when a file sets a keymap without `lsg.keymap`
- [x] 2.3 Count the rows `logseq` lists in `<leader>sk` with `mise run nvim:try` on a copy of logseq-encode-garden

## 3. Docs

- [x] 3.1 Have lesson 04 type `logseq` in `<leader>sk` before it narrows to `\u`, and make `mise run nvim:first-session` follow it
- [x] 3.2 Add the word to `lsg/Keymap/Space-sk`, the Neovim Cheat Sheet, `:help lsg-keys` and Feedback Ledger entry 23
