## Why

In Logseq 0.10.15 a block that other blocks reference shows how many at its right, and a click on the number lists them ([`block-refs-count` in block.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2378-L2393)). In LazyVim with `lsg`, you learn that a block is referenced only from `K`'s popup, on the block's `id::` value or on a reference to it, so a block you are about to change or delete gives no sign that other pages depend on it ([Issue #1349](https://github.com/codekiln/logseq-gardener/issues/1349)).

## What Changes

- `lsg lsp` puts a code lens such as `2 references` on the first line of each block that other blocks reference, counting the blocks as Logseq does.
- The lens runs a new command, `lsg.blockReferences`, which answers with every reference and embed of the block. In Neovim the plugin puts them in the quickfix list, as LazyVim's `<leader>cc` runs a lens.
- The server asks the editor to fetch lenses again when a change elsewhere in the garden changes the count on an open page.
- `K`'s reference count on a block counts blocks the same way, so the two numbers agree.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: adds the block reference lens, the `lsg.blockReferences` command and the lens refresh.
- `neovim-plugin`: the plugin answers `lsg.blockReferences` with the quickfix list, and `lsg_codelens` also switches the block counts.

## Impact

- `crates/logseq-gardener-sdk/src/index/`: a count of the blocks that reference a block, and the lenses of a document.
- `crates/logseq-gardener-lsp/src/features/code_lens.rs` and `commands.rs`: the lens, the command and the refresh.
- `lua/lsg/server.lua` and `lua/lsg/commands.lua`: the lens command's handler.
- The audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Block-References-and-Embeds`, the How-To step on block references, and the cheat sheet.
