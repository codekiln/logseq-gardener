## 1. Server

- [x] 1.1 Give a `((` item for a block with no id a text edit that writes the typed text back, and an `lsg.writeBlockId` command that carries the referencing document, the offset after `((` and the typed text
- [x] 1.2 Make `lsg.writeBlockId` check the typed text and the block, then send the id line and the reference in one workspace edit, replacing the rest of the name after the cursor too, and write neither when one has changed
- [x] 1.3 Rewrite `tests/lsp_block_ids.rs` for the accept-time write, with tests for changed typed text, a cursor inside the name and typed text outside ASCII

## 2. Neovim

- [x] 2.1 Add a `workspace/applyEdit` handler in `lua/lsg/completion.lua`, set in `lua/lsg/server.lua`, that moves the cursor after a written reference
- [x] 2.2 Make `tests/nvim/block_completion.lua` fail when a `<C-n>` press or `<Esc>` leaves a reference to an id no block holds, and when the cursor isn't after an accepted reference
- [x] 2.3 Update `.mise/tasks/lsp/nvim-check` and `tests/journeys/reference_a_block.lua` to take the id from the command and wait for the reference

## 3. Check

- [x] 3.1 Confirm `mise run nvim:lazyvim-check` fails on the old server and passes with the change
- [x] 3.2 Run `mise run lsp:nvim-check`, `cargo test` and `mise run lsp:journeys` on a copy of logseq-encode-garden
