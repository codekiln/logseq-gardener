## Why

Since [PR #1623](https://github.com/codekiln/logseq-gardener/pull/1623), each garden row of a snacks.nvim picker starts with its page name, such as `Fruit/Citrus/Lemon`. What you type still filters the rows by the file's path, so typing the name you see finds nothing, and a page whose `title::` differs from its file name can't be found by its title at all ([Issue #1625](https://github.com/codekiln/logseq-gardener/issues/1625)).

## What Changes

- Typing in a snacks.nvim picker matches a garden row by the page name the row shows, as well as by the file's path and the rest of the text the source gives it.
- It works in every picker whose rows show page names, with no configuration, and stops when `picker_names` is off.

## Capabilities

### New Capabilities

### Modified Capabilities

- `neovim-plugin`: a new requirement, *Filter picker rows by page name*, next to *Show page names in pickers and the quickfix list*.

## Impact

- `lua/lsg/picker.lua` wraps snacks.nvim's matcher as it already wraps the file name format and the preview.
- `tests/nvim/picker_names.lua` types a title, a journal title and a path into `gr`'s picker.
- The Linked references row of `lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages` and lesson 3 of the book lose their note that typing matches only the path.
