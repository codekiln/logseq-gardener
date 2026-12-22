## 1. Plugin

- [x] 1.1 Open the clicked link with go to definition on `<LeftRelease>` in normal mode in `lua/lsg/link.lua`, skipping plain text, the end of a line, a block's own `id::` value and a window with `'winfixbuf'`
- [x] 1.2 Add the `link_click` key to `lua/lsg/keys.lua` and its default to `lua/lsg/init.lua`

## 2. Checks

- [x] 2.1 Cover each scenario in `tests/nvim/link_click.lua` and run it from `mise run lsp:nvim-check`
- [x] 2.2 Run `openspec validate open-link-on-click --strict`

## 3. Docs

- [x] 3.1 Name the click in the book's lesson on following links, the Neovim guide and the cheat sheet
- [x] 3.2 Set the Follow a link row of the Links and Pages audit to Works and remove its gap
