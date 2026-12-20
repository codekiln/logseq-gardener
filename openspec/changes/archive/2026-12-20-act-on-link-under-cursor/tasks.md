## 1. Find and act on the link under the cursor

- [x] 1.1 Add `tests/nvim/link.lua`, run by `mise run lsp:nvim-check`, with checks for `yir`, `yar`, `\yl` on a page reference, a tag, a tag with spaces and a block reference in an embed; `var` and `cir`; `dar` on plain text; and the entries of `\l` on a page with no file.
- [x] 1.2 Add `lua/lsg/link.lua`, which finds the link through `textDocument/documentHighlight` and holds the text objects, the copy key and the menu.
- [x] 1.3 Add the default keys `ir`, `ar`, `<localleader>yl` and `<localleader>l` in `lua/lsg/keys.lua` and `lua/lsg/init.lua`, and rename the which-key group at `<localleader>y` to `copy`.
- [x] 1.4 Check in `tests/nvim/lazyvim.lua` that `yir` works beside mini.ai and that `yi(` still reaches mini.ai, and run `mise run lsp:nvim-check` and `mise run nvim:lazyvim-check`.
- [x] 1.5 Show LazyVim's LSP keys in the `\l` menu when LazyVim is loaded and Neovim's default LSP keys otherwise, checked in `tests/nvim/link.lua` and `tests/nvim/lazyvim.lua`.
- [x] 1.6 Take the `[[Page]]` inside `[label]([[Page]])` as the link, treat a block's own `id::` value as the block, and show the key set for `copy_link` in the `\l` menu, checked in `tests/nvim/link.lua` with a property key and a planning date.

## 2. Document the keys

- [x] 2.1 Add the keys to `lsg/How To/Edit a Logseq Graph in Neovim`.
- [x] 2.2 Add `yar`, `\yl` and `\l` to the book's link lesson.
- [x] 2.3 Add a journal entry in `logseq-gardener-docs/journals/2026_12_20.md`.
