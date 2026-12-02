## 1. SDK

- [x] 1.1 Add `GardenIndex::block_reference_at` to `index/new_ids.rs`, returning the id of the block that holds an offset, or a new id with its `BlockIdWrite`
- [x] 1.2 Refuse an offset before the first bullet, a block whose id Logseq keeps on another block and a block whose `id::` value is not a UUID
- [x] 1.3 Unit tests for a block with an id, a block without one, a nested block, a block that opens with a code block and each refusal

## 2. Server

- [x] 2.1 Add the `lsg.blockReference` command to `features/commands.rs` and list it in `executeCommandProvider`
- [x] 2.2 Share the `workspace/applyEdit` of an id line between `lsg.writeBlockId` and `lsg.blockReference`

## 3. End-to-end tests

- [x] 3.1 Add `tests/lsp_block_reference.rs` covering the capability, a block with an id, a block without one in an open buffer at its version, a closed file with UTF-16 positions, the same id on a second request and the refusals

## 4. Neovim and documentation

- [x] 4.1 Add the `:LsgCopyBlockRef` step to `lsg/How To/Edit a Garden in Neovim`
- [x] 4.2 Extend `mise run lsp:nvim-check` to run `:LsgCopyBlockRef` twice and `:LsgCopyBlockRef!` on a block without an id
- [x] 4.3 Add `lsg.blockReference` to `lsg/Ref/Command Line` and to `lsg lsp help`
- [x] 4.4 Record the command's response time on the encode garden in the PR
