## Why

Logseq's menu for a selection of blocks sets a heading on every selected block and copies the references or embeds of every selected block. In `lsg`, `\yr` and `\ye` copy one block at a time, and a heading needs `/h1` to `/h6` typed in each block. [Issue #1327 · Set headings and copy references and embeds for every block of a visual selection](https://github.com/codekiln/logseq-gardener/issues/1327) tracks the gap, which the audit of Logseq Desktop's outline editing found. Headings are common in codekiln's journals, so setting them on several blocks at once saves real work.

## What Changes

- `\yr` and `\ye` work in visual mode, and `:Lsg ref` and `:Lsg embed` take a line range. They copy one reference or embed for each block of the selection, in the text Logseq's "Copy block refs" and "Copy block embeds" copy, and write the `id::` line of each block that has none, in one edit.
- `lsg.blockReference` takes a `range` in place of the `position`, and answers with the text for the whole selection.
- A new server command, `lsg.setHeading`, sets heading 1 to 6, the automatic heading or no heading on the block at a position, or on every block of a range, as Logseq's heading menu does.
- A new key, `\H`, in normal and visual mode, asks for the heading with `vim.ui.select`; a count from 1 to 6, as in `2\H`, sets that level without asking. `:Lsg heading {1-6,auto,none}` does the same from the command line and takes a line range.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: `lsg.blockReference` takes a range; new requirements for `lsg.setHeading`.
- `neovim-plugin`: the `heading` subcommand and the range for `ref` and `embed` in "The Lsg command", the `\H` key and the visual-mode `\yr` and `\ye` in "Default keys in a Logseq graph buffer", and the visual-mode check in "Default keys meet no LazyVim key".

## Impact

- `crates/logseq-gardener-sdk/src/index/`: the references for a range in `new_ids.rs`, a new `headings.rs`, and the level of each block in `task_markers.rs`.
- `crates/logseq-gardener-lsp/src/features/commands.rs`: the range for `lsg.blockReference` and the new `lsg.setHeading`.
- `lua/lsg/`: `commands.lua`, `keys.lua` and `init.lua`, and the `:Lsg` description in `plugin/lsg.lua`.
- Tests: `tests/lsp_block_reference.rs`, `tests/lsp_headings.rs`, `tests/nvim/defaults.lua`, `tests/nvim/lazyvim.lua` and `.mise/tasks/lsp/nvim-check`.
- `logseq-gardener-docs`: the Outline Editing audit page, the Neovim Cheat Sheet, `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, `lsg/Ref/Command-Line`, and a journal entry.
