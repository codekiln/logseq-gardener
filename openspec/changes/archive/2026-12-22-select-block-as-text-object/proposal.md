## Why

Logseq selects whole blocks with `Esc`, `Shift+Up` and `Shift+Down`, and then cuts, copies or deletes each selected block with its children. In Neovim a person has to count the block's lines and its children's lines to do the same with `d` or `y`. [Issue #1328 · Select a block with its children as a text object](https://github.com/codekiln/logseq-gardener/issues/1328) tracks the gap, which the audit of Logseq Desktop's outline editing found.

## What Changes

- `aO` selects the Logseq block under the cursor with its children, as whole lines, so `daO`, `yaO`, `caO` and `vaO` delete, copy, change and select it. A count adds the blocks after it at the same level.
- `iO` selects the block alone: its first line, its property lines and any other lines above its first child.
- `diO` moves the deleted block's children up one level into its place, so each child stays one level below its parent.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for the block text object, a new row in "Default keys in a Logseq graph buffer", and `iO` and `aO` beside `ir` and `ar` as exceptions in "Default keys meet no LazyVim key".

## Impact

- `lua/lsg/outline.lua`: the text object, built on the outline helpers that `Tab` and `Alt-j` already use.
- `lua/lsg/keys.lua` and `lua/lsg/init.lua`: the default keys `iO` and `aO`.
- `tests/nvim/block_object.lua`, `tests/nvim/lazyvim.lua` and `.mise/tasks/lsp/nvim-check`: checks for each operator and for `aO` beside mini.ai.
- `logseq-gardener-docs`: the Outline Editing audit page, the Neovim Cheat Sheet, `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, lesson 05 of the book and its plan, and a journal entry.
