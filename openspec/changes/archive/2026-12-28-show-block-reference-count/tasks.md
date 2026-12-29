## 1. Count and lens

- [x] 1.1 Add a count of the distinct blocks that reference a block id to `GardenIndex`, and the block lenses of a document
- [x] 1.2 Use the count in the block hover's reference count
- [x] 1.3 Answer `textDocument/codeLens` with a lens on each referenced block, after the namespace lens
- [x] 1.4 Add `lsg.blockReferences` and list it in `executeCommandProvider`
- [x] 1.5 Send `workspace/codeLens/refresh` when the lenses of an open document change

## 2. Neovim

- [x] 2.1 Answer `lsg.blockReferences` in `lua/lsg/server.lua` with the quickfix list
- [x] 2.2 Check the lens command in `mise run lsp:nvim-check`

## 3. Tests and docs

- [x] 3.1 End-to-end tests in `tests/lsp_code_lens.rs` for the count, an unreferenced block, an unsaved reference and the command
- [x] 3.2 Update the audit row and the Gaps and plans table of `lsg/Ref/Logseq-Desktop-in-Neovim/Block-References-and-Embeds`
- [x] 3.3 Add the count to the How-To step on block references and the cheat sheet
- [x] 3.4 Add a journal entry for today
