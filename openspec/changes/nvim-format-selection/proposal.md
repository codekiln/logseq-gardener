## Why

In Logseq, `Mod+B`, `Mod+I`, `Mod+Shift+H` and `Mod+Shift+S` wrap selected text in bold, italics, highlight or strikethrough markers, and the same key takes them off. The live view's block editor gained these keys, but in Neovim with `lsg` a person still types each marker by hand, so the Outline editing row of the Logseq Desktop audit stays at Partly. [Issue #2290 · Bold, italicize, highlight and strike a selection in Neovim, as Logseq's Mod keys do](https://github.com/codekiln/logseq-gardener/issues/2290) tracks the gap. Neovim has no Mod keys for this, and visual `\b` already sets priority B, so the keys need a home that a LazyVim user can find in which-key and remember by Logseq's own letters. The design's Context compares the places the keys could go.

## What Changes

- In visual mode, `<localleader>f` opens a which-key group named `format`, with `b` for bold, `i` for italics, `h` for highlight and `s` for strikethrough, the letters of Logseq's keys. Each key wraps the selection in `**`, `*`, `==` or `~~`, or takes the markers off when they sit just outside the selection, as Logseq's `format-text!` does.
- `:Lsg bold`, `:Lsg italic`, `:Lsg highlight` and `:Lsg strike` do the same on the last visual selection when given a range. With no range they write the pair of markers after the cursor and start Insert mode between them, as Logseq does with nothing selected.
- The formatting row of the Outline editing audit becomes Works, and the keys reach the Neovim Cheat Sheet, their pages under `lsg/Keymap` and the book plan.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for formatting a selection, with its keys and its `:Lsg` subcommands.

## Impact

- `lua/lsg/markup.lua` (new): the function that wraps or unwraps the selection.
- `lua/lsg/keys.lua`, `lua/lsg/init.lua`, `lua/lsg/commands.lua` and `plugin/lsg.lua`: the keys, the which-key group and the subcommands.
- `tests/nvim/format_selection.lua` and `.mise/tasks/lsp/nvim-check`: checks for each case.
- `logseq-gardener-docs`: the Outline editing audit page, the Neovim Cheat Sheet, key pages, the book plan and a journal entry.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
