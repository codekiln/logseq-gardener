## Why

codekiln keeps hundreds of flashcards in a Logseq garden and edits that garden in LazyVim, yet reviewing a card still means opening Logseq Desktop ([Issue #1171](https://github.com/codekiln/logseq-gardener/issues/1171)). The published site can review cards, but its scores vanish when the tab closes, so it cannot stand in. A review in Neovim is only worth having if Logseq Desktop agrees with it afterwards: a card scored in Neovim must come due in Logseq when Logseq itself would have scheduled it, and the reverse. That means writing the same properties, in the same format, with the same arithmetic, into the same files Logseq reads. The options weighed were a read-only preview, which is safe but leaves every review to Logseq, and a scheduler of lsg's own, which would split the schedule in two. This change copies Logseq 0.10.15's scheduler exactly and tests it against that version's source; the design's Context holds the evidence and the known gaps.

## What Changes

- lsg computes a card's next review date the way Logseq 0.10.15 does: the same SuperMemo SM-5 arithmetic, the same two settings from `logseq/config.edn`, the same rule that a forgotten card comes back at the next midnight, and the same text in the six `card-*` properties. The code lives in lsg's Rust library, so the language server and any later tool compute the same date.
- The SDK gains an edit that writes those properties into a card block the way Logseq's `insert-properties` does, changing no other text of the block.
- `lsg lsp` gains `lsg.cardDecks`, which lists the garden's `{{cards}}` decks and `All` with due and total counts; `lsg.deckCards`, which lists a deck's due cards in Logseq's order; and `lsg.scoreCard`, which scores one card, sends the property edit to the editor and updates `logseq/srs-of-matrix.edn`.
- The Neovim plugin gains `<localleader>f` and `:Lsg cards [deck]`: a snacks picker of decks with their counts, then a floating review window that shows the front, reveals the answer and clozes with `s`, and scores with `f`, `t` and `r`, as Logseq's review dialog does. The window shows the due count and an empty state.
- The audit page for flashcards, the Neovim cheat sheet and the docs journal describe the review.

## Capabilities

### New Capabilities

- `lazyvim-flashcard-review`: choosing a deck, reviewing its due cards and scoring them from Neovim, and how the plugin protects unsaved buffers while it writes the schedule.

### Modified Capabilities

- `garden-card-decks`: adds Logseq 0.10.15's scheduling of a scored card and the property edit that records it, so every part of lsg that scores a card computes the same schedule.

## Impact

- `crates/logseq-gardener-sdk/src/card_schedule.rs`, the new scheduler, and `src/index/card_writes.rs`, the property edit, with tests replayed from Logseq 0.10.15's source.
- `crates/logseq-gardener-lsp/src/features/commands.rs`, `clock.rs` and the garden index's query code.
- `lua/lsg/`: a new review module, a key, a `:Lsg` subcommand and its completion.
- `logseq-gardener-docs/pages/`: the Flashcards audit row, the Neovim cheat sheet and a journal entry.
- lsg needs no new library. A script in this change's `experiments/replay-logseq-srs/` folder ran Logseq 0.10.15's own scheduling code once and saved each score's input and result as test cases in `crates/logseq-gardener-sdk/tests/fixtures/logseq-srs-0.10.15.json`.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
