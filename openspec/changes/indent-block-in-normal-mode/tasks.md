## 1. Indent and outdent in normal mode

- [x] 1.1 Add checks to `tests/nvim/outline.lua` for normal-mode `<Tab>` and `<S-Tab>`, the cursor's column, `u`, `.`, a count, and the jump forward on the page's properties.
- [x] 1.2 In `lua/lsg/outline.lua`, map normal-mode `<Tab>`, `<S-Tab>` and `<C-i>`, and add `repeat_indent_outdent` for `.`.
- [x] 1.3 Check normal-mode `<S-Tab>` inside LazyVim in `tests/nvim/lazyvim.lua`, and run `mise run lsp:nvim-check` and `mise run nvim:lazyvim-check`.

## 2. Document the keys

- [x] 2.1 Add the normal-mode keys, `<C-i>` and the terminal note to `lsg/How To/Edit a Logseq Graph in Neovim`.
- [x] 2.2 Add normal-mode `Tab` and `Shift-Tab` to lesson 02 of the LazyVim Logseq book.
- [x] 2.3 Add a journal entry in `logseq-gardener-docs/journals/2026_12_20.md`.
