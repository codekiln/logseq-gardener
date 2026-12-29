## 1. Plugin

- [x] 1.1 Add `lua/lsg/image.lua`: attach snacks.nvim's document view to a graph buffer, wrap `Snacks.image.config.resolve` to find `assets/` links at the graph's root, including in the Journals view, and clean up placements when the buffer is wiped
- [x] 1.2 Add the `images` option to `lua/lsg/init.lua` and call `lsg.image` from the `LspAttach` handler
- [x] 1.3 Report snacks.nvim and the terminal's image support in `lua/lsg/health.lua`
- [x] 1.4 Add a headless test with a stand-in snacks.nvim that checks the attach, the resolved paths, `images = false` and a missing snacks.nvim

## 2. Docs

- [x] 2.1 Document the `images` option and image drawing in `doc/lsg.txt`, crediting snacks.nvim
- [x] 2.2 Update the Assets audit row to Partly with a Learn it link, and replace its Gaps and plans row with the resizing gap, Issue #1828
- [x] 2.3 Update the book lesson on images and the Neovim cheat sheet
- [x] 2.4 Add a journal entry for 2026-12-29

## 3. Try and verify

- [x] 3.1 Build with `mise run build:release` and try an image link with `mise run nvim:try --garden` on logseq-encode-garden
- [x] 3.2 Run `mise run docs:check`, the plugin tests and `openspec validate --strict`
