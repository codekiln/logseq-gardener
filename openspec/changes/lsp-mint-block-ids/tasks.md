## 1. SDK

- [x] 1.1 Keep each bullet's start and normalized first line in `IndexedDocument`
- [x] 1.2 Add `new_block_id()` in Logseq's form, with a unit test of its form and of two ids differing
- [x] 1.3 Add `BlockIdWrite` and the planned edit: indentation, placement after the block's property lines, and the text inserted
- [x] 1.4 Offer blocks without an id in `block_candidates` after three typed characters, with `write_id` set
- [x] 1.5 Add `id_line_edit`, which checks the bullet, its first line and the absence of an id in the current text
- [x] 1.6 Unit tests for placement with and without properties, a nested tab-indented block, the threshold and a refused write
- [x] 1.7 Write the id before the text of a block that opens with a code block, a quote, a table or an Org block, with a unit test

## 2. Server

- [x] 2.1 Turn `write_id` into `additionalTextEdits` for the same buffer and into the `lsg.writeBlockId` command otherwise
- [x] 2.2 Add `features/commands.rs` answering `workspace/executeCommand` with `workspace/applyEdit`, using the buffer version for an open file
- [x] 2.3 Advertise `executeCommandProvider` with `lsg.writeBlockId`

## 3. End-to-end tests

- [x] 3.1 Add tests for the same buffer, another closed file, another open unsaved buffer, a block with properties, the threshold and a refused write

## 4. Neovim and documentation

- [x] 4.1 Extend `mise run lsp:nvim-check` to pick a block without an id in another file and check both files
- [x] 4.2 Update `lsg/How To/Edit a Garden in Neovim`, `lsg lsp help` and the command-line reference
- [x] 4.3 Record `((` completion response time on the encode garden in the PR
