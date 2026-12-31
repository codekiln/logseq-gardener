## 1. Server

- [ ] 1.1 Turn `blocks::move_block` into `move_blocks` over a run of blocks, with unit tests for a run moving up, down, and across a parent's neighbour
- [ ] 1.2 Add `blocks::shift_run` for a selection's indent, outdent and moves, with unit tests from the spec's scenarios
- [ ] 1.3 Take `last` in the edit request's `indent`, `outdent`, `move-up` and `move-down` actions, and send the run's edit as one `workspace/applyEdit`
- [ ] 1.4 Add `blocks::outline_text` and the `lines` of the block text request, with unit tests for children, `id::` lines and indentation

## 2. Browser

- [ ] 2.1 Send Tab, Shift+Tab and the move keys for the selection, and select the moved blocks again
- [ ] 2.2 Copy the selection with `Mod+C`, and cut it with `Mod+X` through the existing removal
- [ ] 2.3 Add a browser test that runs each key against a Neovim buffer and checks the text, one undo and the selection, and run it in CI

## 3. Docs

- [ ] 3.1 Update the block selection rows of the Logseq Desktop in Neovim audit, the live view How-To and lesson 11
- [ ] 3.2 Add the journal entry
