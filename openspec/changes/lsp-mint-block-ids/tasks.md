## 1. SDK

- [ ] 1.1 Keep each bullet's start and normalized first line in `IndexedDocument`
- [ ] 1.2 Add `new_block_id()` in Logseq's form, with a unit test of its form and of two ids differing
- [ ] 1.3 Add `BlockIdWrite` and the planned edit: indentation, placement after the block's property lines, and the text inserted
- [ ] 1.4 Offer blocks without an id in `block_candidates` after three typed characters, with `write_id` set
- [ ] 1.5 Add `GardenIndex::write_block_id`, which checks the bullet, its first line and the absence of an id in the current text
- [ ] 1.6 Unit tests for placement with and without properties, a nested tab-indented block, the threshold and a refused write

## 2. Server

- [ ] 2.1 Turn `write_id` into `additionalTextEdits` for the same buffer and into the `lsg.writeBlockId` command otherwise
- [ ] 2.2 Add `features/commands.rs` answering `workspace/executeCommand` with `workspace/applyEdit`, using the buffer version for an open file
- [ ] 2.3 Advertise `executeCommandProvider` with `lsg.writeBlockId`

## 3. End-to-end tests

- [ ] 3.1 Add tests for the same buffer, another closed file, another open unsaved buffer, a block with properties, the threshold and a refused write

## 4. Neovim and documentation

- [ ] 4.1 Extend `mise run lsp:nvim-check` to pick a block without an id in another file and check both files
- [ ] 4.2 Update `lsg/How To/Edit a Garden in Neovim`, `lsg lsp help` and the command-line reference
- [ ] 4.3 Record `((` completion response time on the encode garden in the PR
