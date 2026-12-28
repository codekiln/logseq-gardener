## Why

In Logseq 0.10.15 a person splits a page by dragging a block's bullet onto another page, and the block takes its children and its `id::` with it. In LazyVim with `lsg` the same move takes six steps: `daO`, a link to the new page, `gd`, `Vp`, `:wall` and a jump back. [Issue #1546 · Move a block with its children to another page in one step, as dragging it does in Logseq](https://github.com/codekiln/logseq-gardener/issues/1546) asks for one key, so splitting a page, as lesson 10 of the LazyVim Logseq book shows, stays quick.

## What Changes

- `lsg lsp` gains the server command `lsg.moveBlocks`. It takes the block at a position, or every block a range touches, with their children, removes them from the page, and adds them at the end of a page named by title, alias or new name, creating the page's file when it has none. The blocks keep their text, their properties and their `id::` lines, so references to them still work.
- `:Lsg move [page]` runs the command at the cursor or on a line range. With no page it types `:Lsg move ` on the command line, which completes page names, as `:Lsg page` does. The move changes both pages in Neovim without saving them, as `<Space>cr` does for a rename, and `:wall` saves them.
- `\m`, m for move, in normal and visual mode types `:Lsg move ` for the block under the cursor or the selected blocks.
- `:Lsg <Tab>` lists `move`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: adds the requirement for `lsg.moveBlocks` and its refusals.
- `neovim-plugin`: adds the `move` subcommand of `:Lsg` and the `<localleader>m` default key.

## Impact

- `crates/logseq-gardener-sdk/src/index/` gains the plan for a move; `crates/logseq-gardener-lsp/src/features/commands.rs` gains `lsg.moveBlocks`.
- `lua/lsg/commands.lua`, `lua/lsg/keys.lua` and `lua/lsg/init.lua` gain `:Lsg move` and `\m`; `doc/lsg.txt` lists them.
- Tests: Rust tests for the plan and the command, and a Neovim check in `mise run lsp:nvim-check`.
- The audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing` marks the move Works, `lsg/Ref/Neovim-Cheat-Sheet` lists `\m`, and lesson 10 of the book uses it.
