## 1. Server

- [x] 1.1 Add `GardenIndex::new_journal_template` in the SDK, with tests for today, a later day, a past day, white space and text
- [x] 1.2 Make `write_journal_template` call it
- [x] 1.3 Send `template` for each journal from `lsg.recentJournals`, with LSP tests for the scenarios

## 2. Neovim

- [x] 2.1 Draw today's template in the Journals view when the server sends one
- [x] 2.2 Save it on `:w`, with or without edits, and write no file when every line is deleted
- [x] 2.3 Add nvim tests for both scenarios
- [x] 2.4 Try it with `mise run nvim:try --garden` on a copy of a garden with a journal template set

## 3. Docs

- [x] 3.1 Update the Journals row of the Logseq Desktop in Neovim audit and remove its gap
- [x] 3.2 Update the book lesson or How-To that covers the Journals view
- [x] 3.3 Add the docs journal entry
