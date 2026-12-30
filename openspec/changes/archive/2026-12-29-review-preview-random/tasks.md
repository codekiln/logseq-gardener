## 1. SDK

- [x] 1.1 Add the reset values, in Logseq's order, to `card_schedule.rs`, with a test that writes them into a scheduled card and into a card with no properties
- [x] 1.2 Let `GardenIndex::deck_review` give every card of the deck, with a test of a deck with a card not due

## 2. Language server

- [x] 2.1 Take `all` in `lsg.deckCards`
- [x] 2.2 Add `lsg.resetCard`, sharing the card lookup and edit with `lsg.scoreCard`, and list it in the server's commands
- [x] 2.3 Test `all` and `lsg.resetCard`, including a card edited away, in `tests/lsp_flashcards.rs`

## 3. Neovim

- [x] 3.1 Add `P`, `n` and `R` for preview mode and `S` for random mode to the review window, with the title and footer for each mode
- [x] 3.2 Test both modes and Reset in `tests/nvim/cards.lua`
- [x] 3.3 Try both modes on a copy of a real garden with `mise run nvim:try`

## 4. Docs

- [x] 4.1 Update the Flashcards audit row, its Learn it link, and delete its gap row
- [x] 4.2 Update lesson 09, checked against the Feedback Ledger and `book-style.md`
- [x] 4.3 Update `lsg/How-To/Review-Flashcards-in-Neovim`, the Neovim cheat sheet and the docs journal
