## 1. Make `.` repeat `o`

- [x] 1.1 Add checks to `tests/nvim/outline.lua` that fail before the fix: `.` after `o` on a second block with properties and a child, `u` after it, `2o` on a block with properties and a child, and `2.` on a block with properties after `o` on a one-line block.
- [x] 1.2 In `lua/lsg/outline.lua`, set the redo buffer to `g@l` with `operatorfunc` after `o`, replay the count and the text on `.`, and, for `o` with a count, write the second and later blocks with lsg's own `o`.
- [x] 1.3 Check `.` after `o` inside LazyVim in `tests/nvim/lazyvim.lua`, and run `mise run lsp:nvim-check` and `mise run nvim:lazyvim-check`.

## 2. Record the change

- [x] 2.1 Add a journal entry in `logseq-gardener-docs/journals/2026_12_19.md`.
