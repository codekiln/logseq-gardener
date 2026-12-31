## 1. Shared Rust code

- [x] 1.1 Move the indent and outdent code of `plan()` in `live/blocks.rs` into one function that takes a range of lines and the indent unit, and returns the new lines, the cursor's line and `moved`; have `plan()` call it for one block with a tab
- [x] 1.2 Unit-test the function: indent, indent under a collapsed block, direct and logical outdent, a range, spaces, no sibling, no parent, a code fence

## 2. Server command

- [x] 2.1 Add `lsg.indentBlocks` in `features/indent_blocks.rs`, list it in `commands::options()` and dispatch it
- [x] 2.2 Add `tests/lsp_indent_blocks.rs` for the spec's scenarios, end to end

## 3. Neovim

- [x] 3.1 Make `indent_outdent_block` in `lua/lsg/outline.lua` run `lsg.indentBlocks` and apply its answer; remove the Lua rules and the Lua read of `:editor/logical-outdenting?`
- [x] 3.2 Show a notice when no client is attached, the client lacks the command, or the answer times out
- [x] 3.3 Extend `tests/nvim/outline.lua` with logical outdenting through the server; run `mise run lsp:nvim-check` and `mise run nvim:lazyvim-check`

## 4. Try, document and log

- [x] 4.1 `mise run build:release` and `mise run nvim:try --garden` on a copy of logseq-encode-garden: Tab, Shift+Tab, a count, `.`, visual mode, and the live view's Tab
- [x] 4.2 Update the outline-editing row in the Logseq Desktop in Neovim audit, the user guide where it explains Tab, the Changelog bullet and the journal entry file
