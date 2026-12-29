## 1. SDK

- [x] 1.1 Add the summary's text, with Logseq's spacing and truncated percentages, to `card_schedule.rs`, with a test of 2 of 3 remembered
- [x] 1.2 Add the edit that inserts the summary as the first child of a `{{cards}}` block to `card_writes.rs`, with tests for a block with no children, a block with a summary already, and a block edited away
- [x] 1.3 Give the address of the `{{cards}}` block under a position from `card_decks.rs`

## 2. Language server

- [x] 2.1 Answer `hereBlock` in `lsg.cardDecks`
- [x] 2.2 Add `lsg.writeReviewSummary`, sharing the edit sending with `lsg.scoreCard`, and list it in the server's commands
- [x] 2.3 Test `hereBlock` and `lsg.writeReviewSummary`, including a block edited away, in `tests/lsp_flashcards.rs`

## 3. Neovim

- [x] 3.1 Keep the deck block's address and count the accepted scores in the review window, and write the summary after the last score of a review opened from a `{{cards}}` block
- [x] 3.2 Test the summary from the deck's line, and no summary for a named deck, in `tests/nvim/cards.lua`
- [ ] 3.3 Try the summary on a copy of a real garden with `mise run nvim:try`

## 4. Docs

- [x] 4.1 Update the Flashcards audit row, its Learn it link, and delete its gap row
- [x] 4.2 Update lesson 09, checked against the Feedback Ledger and `book-style.md`
- [x] 4.3 Update `lsg/How-To/Review-Flashcards-in-Neovim` and the docs journal
