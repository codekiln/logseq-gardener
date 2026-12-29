## 1. Server

- [ ] 1.1 Read a range of journal dates in `crates/logseq-gardener-sdk/src/journals.rs`, with unit tests for a year, a month, a day, a span, an end before the start and text that is not a range.
- [ ] 1.2 List the journal files of a range, newest first, in the SDK index.
- [ ] 1.3 Add `lsg.journalFiles` to the language server, with end-to-end tests in `tests/lsp_journal_files.rs`.

## 2. Neovim plugin

- [ ] 2.1 Make `:Lsg search <range>` search the journals of the range, and `\/` on a journal search its month, its year with `1\/` and every journal with `2\/`.
- [ ] 2.2 Check both in `.mise/tasks/lsp/nvim-check`.

## 3. Documentation

- [ ] 3.1 Add a row for searching a range of journals to the Search audit page and clear its Gaps and plans entry.
- [ ] 3.2 Add the journal search to the key page for `\/`, the Neovim Cheat Sheet and the lesson where a reader learns `\/`.
- [ ] 3.3 Add a journal entry in `logseq-gardener-docs/journals/2026_12_28.md`.
