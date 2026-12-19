## 1. Plugin

- [x] 1.1 Seed `-` in a new empty page or journal buffer from the `FileType` handler in `lua/lsg/outline.lua`
- [x] 1.2 Seed `-` after `:Lsg journal` when the answer has `exists` false and no `template`, in `lua/lsg/commands.lua`
- [x] 1.3 Put a space before the first character typed after a lone `-`, on InsertCharPre, in `lua/lsg/outline.lua`
- [x] 1.4 Add `hide_snippets_source`, its `enabled` function in `lua/lsg/completion.lua` and its spec in `lazy.lua`

## 2. Checks

- [x] 2.1 Cover the three requirements in headless Neovim checks under `tests/nvim/`, run by `mise run nvim:lazyvim-check`
- [x] 2.2 Add `mise run nvim:first-session`, which presses the keys of the first-session chapters in tmux and checks the screen and the saved files
- [x] 2.3 Run `openspec validate ease-first-neovim-session --strict`

## 3. Docs

- [x] 3.1 Say in the Neovim guide and cheat sheet what a new journal holds and that blink.cmp's Snippets source is off
