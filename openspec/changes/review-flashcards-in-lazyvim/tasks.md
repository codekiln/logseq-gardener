## 1. Test cases recorded from Logseq's code

- [x] 1.1 Add `experiments/replay-logseq-srs/` with a README and a script that fetches `srs.cljs` at the `0.10.15` tag, runs its `fix-2f`, `get-of`, `set-of`, `interval`, `next-ef`, `next-of-matrix` and `next-interval` word for word under nbb, and prints test cases for a fixed set of card histories and settings
- [x] 1.2 Commit the test cases as an SDK test fixture, with the commit of `srs.cljs` they came from

## 2. Scheduler in the SDK

- [x] 2.1 Add the SM-5 scheduler in a new `card_schedule.rs` module: exact arithmetic order, JavaScript rounding, exact `f64` matrix keys, the score-below-3 rule and the Forgotten next-midnight rule
- [x] 2.2 Format times as `YYYY-MM-DDTHH:MM:SS.mmmZ` and numbers as JavaScript prints them
- [x] 2.3 Read `:srs/learning-fraction` and `:srs/initial-interval` from `logseq/config.edn` with Logseq's checks
- [x] 2.4 Read and write `logseq/srs-of-matrix.edn`, keeping entry order, and refuse a file that does not parse
- [x] 2.5 Add `card_property_edit` that writes the six lines as `insert-properties` does and finds a moved card by its first line
- [x] 2.6 Unit tests for each scenario in the `garden-card-decks` delta, the test cases recorded from Logseq's code, and the encode garden's recorded schedules

## 3. Language server commands

- [x] 3.1 Add milliseconds and the next local midnight to `clock.rs`
- [x] 3.2 Add deck listing and due-card listing to the garden index, reusing the query index
- [x] 3.3 Add `lsg.cardDecks`, `lsg.deckCards` and `lsg.scoreCard`, register them, and send the block edit through `workspace/applyEdit`
- [x] 3.4 Integration tests over a synthetic fixture garden for each `lazyvim-flashcard-review` server scenario

## 4. Neovim review

- [x] 4.1 Add `lua/lsg/cards.lua`: deck picker, floating review window, phases, keys, footer, empty and finished states
- [x] 4.2 Note each card buffer's state before scoring; write, unload or leave it after the edit; `:checktime` the matrix file
- [x] 4.3 Add the `cards` key `<localleader>f`, the `:Lsg cards` subcommand with completion, and the which-key name
- [x] 4.4 Headless Neovim tests for picking a deck, reviewing a card, a cloze card, the empty state, and the unsaved-buffer case

## 5. Continuity with Logseq Desktop

- [x] 5.1 Add `mise run parity:flashcards`: on a throwaway synthetic garden under `~/.cache`, with an isolated home folder, Logseq Desktop 0.10.15 reviews scheduled cards headless, Neovim reviews a new card, and Logseq reviews that card again; `tests/flashcard_continuity.rs` checks every review and matrix file against lsg's scheduler
- [x] 5.2 Record the result in the pull request

## 6. Documentation

- [x] 6.1 Write `lsg/Ref/Logseq-Desktop-in-Neovim/Flashcards` in the shape of the Outline editing page, with Gaps and plans rows and issues for preview mode, random mode and the summary block, and set the Features table row
- [x] 6.2 Add the review to the Neovim cheat sheet, a How To on reviewing cards and checking a schedule with its limits, and the book plan's Outside the Book list
- [x] 6.3 Open a follow-up issue for the book lesson that turns recall questions into cards
- [x] 6.4 Add the docs journal entry and the pull request's `## Changelog`
- [x] 6.5 Run `mise run docs:check`, `cargo test`, the Lua tests and `openspec validate --strict`
