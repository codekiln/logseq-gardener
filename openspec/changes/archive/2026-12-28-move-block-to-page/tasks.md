## 1. Plan the move in the index

- [x] 1.1 Add `GardenIndex::move_blocks` in `crates/logseq-gardener-sdk/src/index/`, reusing `at_top_level` and `at_end` from `block_pages.rs`, with a refusal type that says why
- [x] 1.2 Test a block with children, a range of blocks at different depths, an alias, a new page, a journal without a file, an empty last bullet, an `id::` line, the same page, and the page properties

## 2. The server command

- [x] 2.1 Add `lsg.moveBlocks` to `crates/logseq-gardener-lsp/src/features/commands.rs`, sending one `workspace/applyEdit` that creates the file when needed and changes both documents
- [x] 2.2 Test the command through the server: the capability, the edit, the answer and a refusal's warning

## 3. Neovim

- [x] 3.1 Add `:Lsg move [page]` with a line range and page-name completion to `lua/lsg/commands.lua`
- [x] 3.2 Add the default key `\m` in normal and visual mode to `lua/lsg/keys.lua` and `lua/lsg/init.lua`, and list both in `doc/lsg.txt`
- [x] 3.3 Add a Neovim check to `mise run lsp:nvim-check` that moves a block with `\m` and a selection to a new page, and add `move` to the subcommands and keys the default checks expect
- [x] 3.4 Move a block on a journal page of a copy of a garden codekiln keeps with `mise run nvim:try`

## 4. Document it

- [x] 4.1 Mark the move Works on `lsg/Ref/Logseq-Desktop-in-Neovim/Outline-Editing` and remove its gap; also mark Shift-Enter Works, which [Issue #1324](https://github.com/codekiln/logseq-gardener/issues/1324) shipped, so the area is Works
- [x] 4.2 List `\m` and `:Lsg move` on `lsg/Ref/Neovim-Cheat-Sheet`
- [x] 4.3 Replace the `**Not yet:**` paragraph of book lesson 10 with a step that uses `\m`, and list `\m` and `:Lsg move` on its Covers: line in the book plan; update `mise run nvim:first-session` to press `\m`
- [x] 4.4 Add today's entry to the docs journal
