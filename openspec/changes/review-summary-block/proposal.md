## Why

When a person finishes a review that they opened from a `{{cards}}` block, Logseq Desktop 0.10.15 writes a short record of the review under that block: how many cards it held, how many scores were given, the day, and how many cards were remembered or forgotten ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L366-L383)). Over weeks the records show whether a deck is sticking. A review in Neovim writes none, so a person who reviews in both apps gets a record only for some days, and the Flashcards audit lists the gap ([Issue #1431](https://github.com/codekiln/logseq-gardener/issues/1431)). The record is a change to a page, so it belongs in `lsg lsp`, where every editor gets it, as a score already is.

## What Changes

- A new server command, `lsg.writeReviewSummary`, inserts Logseq's `Summary: …` block, with its `Remembered` and `Forgotten` children, as the first child of a `{{cards}}` block, through the editor.
- `lsg.cardDecks` also answers where the `{{cards}}` block under the cursor is, so the plugin can name the block it reviews.
- The Neovim review window counts the scores it gives, and when a review opened from a `{{cards}}` block scores its last card outside preview mode, it asks the server to write the summary and says so in the window.
- The Flashcards audit row, its gap row, lesson 09 of the LazyVim Logseq book, the flashcard How To and the docs journal describe the summary.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-card-decks`: the SDK gives the text of Logseq's review summary and the edit that inserts it under a `{{cards}}` block.
- `lazyvim-flashcard-review`: `lsg.cardDecks` names the block under the cursor, `lsg.writeReviewSummary` writes the summary, and the review window writes it at the end of a review opened from a `{{cards}}` block.

## Impact

- `crates/logseq-gardener-sdk/src/card_schedule.rs` and `src/index/card_writes.rs`, `src/index/card_decks.rs`: the summary's text, the edit that inserts it, and the address of the block under the cursor.
- `crates/logseq-gardener-lsp/src/features/cards.rs` and `commands.rs`: the new command and the block address in `lsg.cardDecks`. An older plugin ignores the new field and writes no summary. A newer plugin talking to an older server gets no block address, so it writes no summary.
- `lua/lsg/cards.lua`: the score count and the call at the end of a review.
- Docs: the Flashcards audit page, lesson 09, `lsg/How-To/Review-Flashcards-in-Neovim` and the docs journal.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
