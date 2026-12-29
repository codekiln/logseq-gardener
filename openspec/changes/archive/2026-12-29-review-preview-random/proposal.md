## Why

Logseq Desktop 0.10.15's flashcard review has two switches in its header that the Neovim review lacks ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L603-L725)). Preview mode shows every card of a deck, due or not, so a person can read a deck through before it comes due, and its Reset button clears a card's schedule so the card is due again now. Random mode shuffles the cards, so a person stops learning a card from the one before it. A person who reviews in Neovim has no way to do either, and the Flashcards audit lists the gap ([Issue #1430](https://github.com/codekiln/logseq-gardener/issues/1430)). The review window already answers single keys taken from Logseq's dialog, so the switches become keys in the same window rather than a picker or a setting, and Reset writes the six values Logseq's Reset writes, so Logseq Desktop agrees with the reset card.

## What Changes

- In the review window, `P` switches preview mode on and off. Preview shows every card of the deck from the first one, `s` shows and hides the answers, `n` moves to the next card, and `R` resets the shown card's schedule.
- `S` switches random mode on and off. With it on, the cards still to come are shuffled; with it off, they return to the deck's order.
- `lsg.deckCards` takes an optional `all`, which answers every card of the deck in the deck's order instead of the due cards.
- A new server command, `lsg.resetCard`, writes the six `card-*` values of Logseq's Reset into a card through the editor, as `lsg.scoreCard` writes a score.
- The Flashcards audit page, its gap row, lesson 09 of the LazyVim Logseq book, the flashcard How To and the docs journal describe the new keys.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-card-decks`: the SDK gives the values of a reset card, and lists a deck's cards in review form whether or not they are due.
- `lazyvim-flashcard-review`: `lsg.deckCards` answers every card on request, `lsg.resetCard` resets a card, and the review window gains preview mode, random mode, Next and Reset.

## Impact

- `crates/logseq-gardener-sdk/src/card_schedule.rs` and `src/index/card_decks.rs`: the reset values and the deck's every card.
- `crates/logseq-gardener-lsp/src/features/cards.rs` and `commands.rs`: `all` and `lsg.resetCard`. An older plugin sends no `all` and gets the due cards as before. A newer plugin talking to an older server gets the due cards in preview and a message that Reset needs a newer `lsg`.
- `lua/lsg/cards.lua`: the keys and the two modes.
- Docs: the Flashcards audit page, lesson 09, `lsg/How-To/Review-Flashcards-in-Neovim`, the Neovim cheat sheet, the book's rehearsal and the docs journal.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
