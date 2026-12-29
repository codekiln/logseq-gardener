## Why

Logseq 0.10.15 draws a block reference as the referenced block's text, so a line reads as prose ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L877-L885)). In LazyVim, `lsg` shows the whole `((uuid))` and then the block's first line in grey, so each line says the id before it says what the block is, and the id takes much of a line that wraps. [Issue #1855](https://github.com/codekiln/logseq-gardener/issues/1855) asks for Logseq's reading.

## What Changes

- In a Logseq graph buffer, the plugin hides each `((uuid))` that has the block's text after it, and the space before the reference, so the line shows the block's text where the reference is written.
- The cursor's line shows the reference as written, as Logseq shows a block's raw text while you edit it, and as the plugin already shows a page link's brackets.
- A reference with no text after it stays as written: a broken reference, and every reference while inlay hints are off with `<Space>uh` or `inlay_hints = false`.
- The server and other editors are unchanged: they still show the block's first line after the reference.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds a requirement that the plugin shows a block reference as its block's text, with the id hidden off the cursor's line.
- `language-server`: the How To says the plugin shows a referenced block's text in place of the reference.

## Impact

- `lua/lsg/hints.lua`, which already adjusts the server's inlay hints before Neovim draws them.
- `tests/nvim/zen.lua`, whose block reference line now breaks at a different place.
- The Block References and Embeds audit page, Rendering in Neovim, and step 14 of the How To on editing a graph in Neovim.
