## 1. Server

- [ ] 1.1 Read each Markdown image link and its `{…}` map from a document in the SDK, with tests for links in text, code spans, properties and links with and without a map
- [ ] 1.2 Plan the edit that writes or takes away an image's size, merging into the map as `resize-image!` does, with tests for each scenario in the language-server delta
- [ ] 1.3 Add `lsg.resizeImage` to `lsg lsp`, refusing a position with no image and a document outside the garden, with a test that runs the command

## 2. Neovim plugin

- [ ] 2.1 Wrap snacks.nvim's `doc.on_update_pre` in `lua/lsg/image.lua` to draw an image at its saved width in graph buffers, and keep each buffer's placements for the resize keys
- [ ] 2.2 Add `\+`, `\-`, `\=` and `:Lsg resize` with counts, the drawn-size fallback, the Journals view message and which-key names
- [ ] 2.3 Extend `tests/nvim/images.lua` for the saved width, the fallback to `doc`, and each resize scenario

## 3. Docs

- [ ] 3.1 Update the Assets audit row and its Gaps and plans table, `:help lsg`, the cheat sheet, the How-To, the book lesson on images and key pages for the new keys
- [ ] 3.2 Add today's journal entry
- [ ] 3.3 Try it with `mise run nvim:try --garden` on logseq-encode-garden
