## Why

In Logseq Desktop 0.10.15, a block that holds `![photo](../assets/photo.png)` shows the image in place of the link ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L989-L1011)). In LazyVim with `lsg`, the link shows as text, and `gx` opens the image outside Neovim, so the Assets audit marks the row Not yet ([Issue #1416](https://github.com/codekiln/logseq-gardener/issues/1416)). LazyVim already installs snacks.nvim, whose image module draws images in a Markdown buffer, but LazyVim leaves the module off.

## What Changes

- In a Logseq graph buffer, the plugin asks snacks.nvim's image module to draw each linked image under its link, with no setup from the reader. A new `images` option, on by default, turns this off.
- In the Journals view, a link such as `../assets/photo.png` finds the image in the graph's `assets/` folder, as it does in the journal's own file.
- `:checkhealth lsg` says whether this terminal can draw images, and what to do when it can't.
- Update the Assets audit row, `:help lsg`, the Neovim cheat sheet and the book lesson that covers images.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds a requirement for showing a linked image in a graph buffer and in the Journals view.

## Impact

- `lua/lsg/image.lua` (new), `lua/lsg/init.lua`, `lua/lsg/health.lua`.
- `doc/lsg.txt`, the Assets audit page, the Neovim cheat sheet, the book lesson on images.
- No server change. No new dependency: snacks.nvim is optional, and without it the link stays text.
