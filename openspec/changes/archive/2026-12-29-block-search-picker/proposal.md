## Why

In Logseq Desktop 0.10.15, `mod+k` searches the text of every block, shows each block under a breadcrumb of its page and parent blocks, and opens the block on Enter. In Neovim with `lsg`, `<Space>sS` finds pages by name and `<Space>/` greps files line by line: a grep result names a file, such as `pages/Fruit___Apple.md`, not a page and its parent blocks, and a block whose words sit on different lines doesn't match. [Issue #1413 · Search the text of every block in a picker, as Logseq's search does](https://github.com/codekiln/logseq-gardener/issues/1413) records the gap the Logseq Desktop audit found.

## What Changes

- `lsg lsp` answers a new command, `lsg.searchBlocks`, with the blocks whose text holds every typed word, matched as the `((` menu matches them, each with its page, parent blocks and text, the current page's blocks first, at most 100.
- The Neovim plugin adds `:Lsg blocks [words]` and the key `<localleader>k`, which open a snacks.nvim picker that searches as you type. Without snacks.nvim, `vim.ui.input` and `vim.ui.select` do the same.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds the `lsg.searchBlocks` command.
- `neovim-plugin`: adds `:Lsg blocks` and `<localleader>k`.

## Impact

- `crates/logseq-gardener-sdk/src/index/block_search.rs` and the matching it shares with the `((` menu in `completion.rs`.
- `crates/logseq-gardener-lsp/src/features/commands.rs`.
- `lua/lsg/blocks.lua`, `lua/lsg/keys.lua`, `lua/lsg/init.lua`, `lua/lsg/commands.lua`, and the generated `doc/lsg.txt`.
- The Search page of the Logseq Desktop in Neovim audit, the Neovim Cheat Sheet, the How-To and a new Keymap page.
