## 1. SDK

- [x] 1.1 Add `RelativeDay` with its word, the day a typed prefix names and the date it gives for a today
- [x] 1.2 Take today's date in `GardenIndex::completions_in` and offer the day's journal in `page_candidates`, with `Candidate::day` set
- [x] 1.3 Add `GardenIndex::journal_title` and `GardenIndex::journal_destination`
- [x] 1.4 Unit tests for each word, a journal with and without a file, the three-character threshold, a page named `Today`, a tag, and a day across a month and a year

## 2. Server

- [x] 2.1 Add `clock::today`, the local date on Unix and Windows with the UTC date as the fallback
- [x] 2.2 Pass the local date to completion and show the day's word as the item's `detail`
- [x] 2.3 Answer `lsg.openJournal` with the journal's file and send `window/showDocument` when the client supports it
- [x] 2.4 Advertise `lsg.openJournal` in `executeCommandProvider`

## 3. End-to-end tests

- [x] 3.1 Add `tests/lsp_journals.rs`: a journal with a file, one without, the three words, a client without `window/showDocument`, and a refused argument

## 4. Neovim and documentation

- [x] 4.1 Add the `:LsgJournal` user command to `lsg/How To/Edit a Garden in Neovim` and run it in `mise run lsp:nvim-check`
- [x] 4.2 Update `lsg/Ref/Command Line` and `lsg lsp help`
- [x] 4.3 Record the response time of `[[today` on the encode garden in the PR
