## 1. Journey

- [x] 1.1 Match, apply and verify a block of today's journal in `tests/journeys/reference_a_block.lua`
- [x] 1.2 Cut the hover text at a character
- [x] 1.3 Run the journey on a copy of the docs garden whose journal for today holds the sampled blocks

## 2. LazyVim check

- [x] 2.1 Add `tests/nvim/block_completion.lua` and run it from `.mise/tasks/nvim/lazyvim-check`
- [x] 2.2 Run the check with the main build and with the released v0.0.132 binary

## 3. Server test and docs

- [x] 3.1 Add the long-block test to `tests/lsp_completion.rs`
- [x] 3.2 Add the entry to the docs journal
- [x] 3.3 Run `openspec validate fix-block-journey-open-buffer --strict` and the existing tests
