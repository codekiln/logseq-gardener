## 1. Plugin

- [ ] 1.1 Add `lua/lsg/image.lua`: attach snacks.nvim's document view to a graph buffer, wrap `Snacks.image.config.resolve` to find `assets/` links at the graph's root, including in the Journals view, and clean up placements when the buffer is wiped
- [ ] 1.2 Add the `images` option to `lua/lsg/init.lua` and call `lsg.image` from the `LspAttach` handler
- [ ] 1.3 Report snacks.nvim and the terminal's image support in `lua/lsg/health.lua`
- [ ] 1.4 Add a headless test with a stand-in snacks.nvim that checks the attach, the resolved paths, `images = false` and a missing snacks.nvim

## 2. Docs

- [ ] 2.1 Document the `images` option and image drawing in `doc/lsg.txt`, crediting snacks.nvim
- [ ] 2.2 Update the Assets audit row to Works with a Learn it link, and delete its Gaps and plans row
- [ ] 2.3 Update the book lesson on images and the Neovim cheat sheet
- [ ] 2.4 Add a journal entry for 2026-12-29

## 3. Try and verify

- [ ] 3.1 Build with `mise run build:release` and try an image link with `mise run nvim:try --garden` on logseq-encode-garden
- [ ] 3.2 Run `mise run docs:check`, the plugin tests and `openspec validate --strict`
