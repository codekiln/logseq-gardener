## 1. Format a selection

- [x] 1.1 Add `tests/nvim/format_selection.lua`, run by `mise run lsp:nvim-check`, with checks for each scenario: each marker, taking markers off, trailing space, bold and italic with `gv`, no selection, a multibyte word, undo and a selection over two lines.
- [x] 1.2 Add `lua/lsg/markup.lua` with the function that wraps or unwraps the selection, and the subcommands `bold`, `italic`, `highlight` and `strike` in `lua/lsg/commands.lua` and `plugin/lsg.lua`.
- [x] 1.3 Add the default keys `bold`, `italic`, `highlight` and `strike` in visual mode in `lua/lsg/keys.lua` and `lua/lsg/init.lua`, and the which-key group `format` at `<localleader>f` in visual mode.
- [x] 1.4 Check in `tests/nvim/lazyvim.lua` that the new visual-mode keys meet no LazyVim key.

## 2. Document the keys

- [x] 2.1 Mark the Bold, italics, highlight and strikethrough row of the Outline editing audit page Works, with its Learn it link, and remove its row from Gaps and plans; update the area's status on the audit index if the page no longer has a gap.
- [x] 2.2 Add the keys to the Neovim Cheat Sheet, give each its page under `lsg/Keymap`, and place each key and subcommand on the book plan.
- [x] 2.3 Add a journal entry file under `logseq-gardener-docs/.journal-entries/2026_12_31/`.
