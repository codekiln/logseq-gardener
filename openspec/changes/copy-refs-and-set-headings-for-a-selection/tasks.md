## 1. Copy the references of a selection

- [x] 1.1 Give each block of a range its level in `task_markers.rs`, and add `GardenIndex::block_references_in` with Logseq's text for references and embeds in `new_ids.rs`.
- [x] 1.2 Take a `range` in `lsg.blockReference`, and write every missing id line in one edit.
- [x] 1.3 Pass the line range from `:Lsg ref` and `:Lsg embed`, and map `\yr` and `\ye` in visual mode.
- [x] 1.4 Test the range in `tests/lsp_block_reference.rs` and the visual `\yr` in `mise run lsp:nvim-check`.

## 2. Set headings

- [x] 2.1 Add `headings.rs` with `GardenIndex::set_heading` and `set_headings`, following Logseq's `set-heading-aux!`.
- [x] 2.2 Add `lsg.setHeading` to the server.
- [x] 2.3 Add `:Lsg heading` with its picker, and the `\H` key with its count, in normal and visual mode.
- [x] 2.4 Test it in `tests/lsp_headings.rs` and in `mise run lsp:nvim-check`, and check `\H` and the other visual keys against LazyVim in `tests/nvim/lazyvim.lua`.

## 3. Document the keys

- [x] 3.1 Update the Outline Editing audit page: the rows for headings and block references, and delete the gap's row.
- [x] 3.2 Add the keys to the Neovim Cheat Sheet and `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim`, with `vaO\yr` as an example, and `lsg.setHeading` to `lsg/Ref/Command-Line`.
- [x] 3.3 Add a journal entry in `logseq-gardener-docs/journals/2026_12_22.md`.
