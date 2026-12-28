## Why

Logseq's Linked References list each page by its name. In LazyVim, the pickers that list the same places, such as references, diagnostics and the quickfix list, show each row's file path instead, and snacks.nvim cuts a long path in the middle, so a reader can't tell two pages of one namespace apart ([Issue #1437 · Show Logseq page names, not file paths, in LazyVim pickers on a garden](https://github.com/codekiln/logseq-gardener/issues/1437)). A Logseq file name is an encoded page name, with `___` for `/`, and a `title::` or a journal's title format can make the name differ from the file entirely. The page name is what the reader thinks in, so it should start each row, with the path one glance away in the preview. The choice that remains open is how much of the pickers to change: `lsg` changes only rows that point into a garden it serves, and leaves every other row, and the reader's own path settings, as they are. The design's Context compares that with a picker of `lsg`'s own.

## What Changes

- `lsg lsp` gains the server command `lsg.pageTitles`, which answers with the title of each page and journal file of the garden: the `title::` or the name the file name encodes, and a journal's date in the graph's `:journal/page-title-format`.
- In a snacks.nvim picker, a row whose file is a page or journal of a garden that `lsg lsp` serves starts with the page's name in place of the path. A long name loses namespace parts from the front, so the page's own name stays. The preview's title shows the file's path. This reaches LazyVim's `gr`, diagnostics, grep and every other picker that lists files.
- The quickfix and location lists show the same names through `'quickfixtextfunc'`, when the user's config sets none.
- The option `picker_names`, on by default, and the `Snacks.toggle` `lsg_picker_names` on `<leader>uR`, R for rows, turn the names off and on.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds the requirement for `lsg.pageTitles`.
- `neovim-plugin`: adds the requirement for page names in pickers and the quickfix list, and the `<leader>uR` key to the table of default keys.

## Impact

- `crates/logseq-gardener-lsp/src/features/commands.rs` gains `lsg.pageTitles`.
- `lua/lsg/picker.lua` is new; `lua/lsg/init.lua`, `lua/lsg/toggle.lua` and `lua/lsg/winbar.lua` change; `doc/lsg.txt` documents the option and key.
- Tests: `tests/lsp_page_titles.rs`, `tests/nvim/quickfix_names.lua` in `mise run lsp:nvim-check`, and `tests/nvim/picker_names.lua` in `mise run nvim:lazyvim-check`.
- The audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Links-and-Pages`, the Neovim Cheat Sheet and lesson 3 of the book describe the names.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
