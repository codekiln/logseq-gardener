## Why

Lesson 04 of the LazyVim Logseq book has the reader find keymaps with LazyVim's keymap picker, `<leader>sk`. No single word lists the keymaps the plugin adds: typing `Lsg` finds the keymaps whose action runs an `:Lsg` command, misses the outline keymaps such as Enter and `Tab`, and lets in LazyVim keymaps such as "Lsp Info" by fuzzy matching ([Issue #1193 · Let <Space>sk find every logseq-gardener keymap by one word](https://github.com/codekiln/logseq-gardener/issues/1193)).

## What Changes

- Every keymap the Neovim plugin sets has a description that starts with `Logseq `, such as `Logseq Today's journal` and `Logseq Indent block`. This covers the keys in a Logseq graph buffer, the fold keys, the outline keys, the display switches, and the keys of the Journals view, the query results buffer and the flashcard review window.
- Descriptions that already named Logseq drop the second mention, so `]r` is `Logseq Next link`, not `Logseq Next Logseq link`.
- The book's lesson 04, the `<Space>sk` keymap page and the Neovim Cheat Sheet show typing `logseq` to list them all.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: every keymap description the plugin sets starts with `Logseq `.

## Impact

- `lua/lsg/`: a new `lsg.keymap` module sets every keymap; the modules that set keymaps call it.
- `tests/nvim/`: tests that compare a description expect the `Logseq ` start; `tests/nvim/defaults.lua` fails when a keymap in a Logseq graph buffer lacks it, or when a file sets a keymap without `lsg.keymap`.
- Docs: lesson 04, `lsg/Keymap/Space-sk`, `lsg/Ref/Neovim-Cheat-Sheet`, `:help lsg-keys`.
