## 1. Plugin

- [x] 1.1 Open the link under the cursor in a window to the right in `lua/lsg/link.lua`, asking the server before splitting, and open it from Shift-click
- [x] 1.2 Add the `link_split` and `link_shift_click` keys to `lua/lsg/keys.lua` and `lua/lsg/init.lua`, `:Lsg split` to `lua/lsg/commands.lua`, and the split to the link menu

## 2. Checks

- [x] 2.1 Cover each scenario in `tests/nvim/link_split.lua` and run it from `mise run lsp:nvim-check`
- [x] 2.2 Run `openspec validate open-link-in-split --strict`

## 3. Docs

- [x] 3.1 Name the key in the Neovim guide and the cheat sheet
- [x] 3.2 Set the Open a page in the right sidebar row of the Links and Pages audit to Works and remove its gap
