## 1. Server

- [x] 1.1 Plan the text and embed edits for the block reference at a range in `crates/logseq-gardener-sdk/src/index/reference_replacements.rs`, with unit tests for properties, the logbook, children, later lines and the cases that get nothing
- [x] 1.2 Offer `Replace with text` and `Replace with embed` from `textDocument/codeAction`, advertise `refactor.inline` and `refactor.rewrite`, and test them in `tests/lsp_code_actions.rs`

## 2. Plugin

- [x] 2.1 Add `:Lsg replace text|embed`, the `\rt` and `\re` keys with a `replace` which-key group, and their keys in the `\l` menu
- [x] 2.2 Test the keys in `tests/nvim/replace_reference.lua` and the defaults in `tests/nvim/defaults.lua`

## 3. Docs

- [x] 3.1 Mark the row Works on `lsg/Ref/Logseq-Desktop-in-Neovim/Block-References-and-Embeds` and remove its gap
- [x] 3.2 Add the keys to lesson 07, the book plan's Covers line, the How-To and the cheat sheet, and check lesson 07 against the book's Feedback Ledger
- [x] 3.3 Add an entry to today's docs journal

## 4. Check

- [x] 4.1 Try `\rt` and `\re` in LazyVim on a worktree of `logseq-encode-garden` with this build
