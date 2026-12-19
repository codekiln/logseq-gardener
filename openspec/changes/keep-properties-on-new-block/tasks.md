## 1. Open a new block after a block's own lines

- [x] 1.1 Add checks to `tests/nvim/outline.lua` that fail before the fix: `o` on the first line and on a property line, Enter at the end of the first line, `u` after `o`, Enter inside the first line, and Enter at the end of a property line.
- [x] 1.2 Map `o` and insert-mode Enter in `lua/lsg/outline.lua` to open the new block after the block's last own line when the block has lines below its first line.
- [x] 1.3 Check Enter through blink.cmp in `tests/nvim/lazyvim.lua`, and run `mise run lsp:nvim-check` and `mise run nvim:lazyvim-check`.

## 2. Record the change

- [x] 2.1 Add a journal entry in `logseq-gardener-docs/journals/2026_12_19.md`.
