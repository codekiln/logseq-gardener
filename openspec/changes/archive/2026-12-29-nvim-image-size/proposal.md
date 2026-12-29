## Why

In Logseq Desktop 0.10.15, dragging an image's edge resizes it and saves the size after the link, as `![photo](../assets/photo.png){:height 331, :width 397}`, and the image then shows at that width ([`resizable-image`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L265-L300), [`resize-image!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1836-L1844)). In LazyVim with `lsg`, snacks.nvim draws each linked image at the size its own settings allow and ignores the saved size, and nothing resizes an image, so the Assets audit marks "Show an image in place" Partly ([Issue #1828](https://github.com/codekiln/logseq-gardener/issues/1828)). logseq-encode-garden alone holds 102 image links with a saved size, so those pages look different in Neovim than in Logseq.

## What Changes

- In a Logseq graph buffer, an image link followed by a saved size, such as `{:height 331, :width 397}`, shows the image at that width, in the same proportion to the image's own size as in Logseq.
- New keys in a graph buffer: `\+` grows the image under the cursor, `\-` shrinks it, and `\=` takes the saved size away, so the image shows at its own size again. A count repeats `\+` and `\-`. `:Lsg resize` does the same with `+`, `-`, `=` or a width in pixels.
- A new `lsg lsp` command, `lsg.resizeImage`, writes the size after an image link the way Logseq writes it, keeping any other keys in the map, or takes the size away.
- Update the Assets audit, `:help lsg`, the Neovim cheat sheet, the How-To and the book lesson that covers images.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds requirements for showing an image at its saved size and for the resize keys and `:Lsg resize`.
- `language-server`: adds the `lsg.resizeImage` command.

## Impact

- `lua/lsg/image.lua`, `lua/lsg/keys.lua`, `lua/lsg/init.lua`, `lua/lsg/commands.lua`.
- `crates/logseq-gardener-sdk/src/index/` (reading image links and planning the edit), `crates/logseq-gardener-lsp/src/features/commands.rs`.
- `doc/lsg.txt`, the Assets audit page, the Neovim cheat sheet, the How-To, the book lesson on images, the key pages under `lsg/Keymap`.
- No new dependency.
