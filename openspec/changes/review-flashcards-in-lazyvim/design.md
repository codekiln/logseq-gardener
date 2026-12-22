## Context

A card is any block that references the page `card`. Logseq 0.10.15 keeps a card's schedule in six properties on the block, and keeps one graph-wide table in `logseq/srs-of-matrix.edn`. The SDK already selects cards and decks and decides which cards are due (`garden-card-decks`); the published site reviews cards but keeps scores only for the visit (`published-flashcards`). Nothing in lsg writes a schedule yet.

Everything below about Logseq comes from [`src/main/frontend/extensions/srs.cljs` at the `0.10.15` tag](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs), [`persist_var.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/persist_var.cljs) and [`property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs), checked against the schedules codekiln's public garden holds.

### How Logseq 0.10.15 schedules a card

- **Scores.** The review dialog's buttons score 1 (Forgotten, `f`), 3 (Took a while to recall, `t`) and 5 (Remembered, `r`).
- **Starting values.** A card with no properties starts with `card-last-interval` -1, `card-repeats` 0 and `card-ease-factor` 2.5.
- **SM-5.** `next-interval` computes a new ease factor `ef' = max(1.3, ef + (0.1 - (5 - q) * (0.08 + 0.02 * (5 - q))))`. It updates the optimal-factor matrix at `[repeats ef]`: `of = OF(repeats, ef)`, then `of' = (1 - f) * of + f * of * (0.72 + 0.07 q)`, rounded to two places, where `f` is `:srs/learning-fraction` (default 0.5). The interval is `OF(1, ef')` when `repeats <= 1`, and `OF(n, ef') * interval(n - 1)` above that, with `OF(1, ·)` defaulting to `:srs/initial-interval` (default 4) and `OF(n, ef)` defaulting to `ef`. The interval is looked up with the unrounded `ef'`, so the lookup key and the stored key can differ in their last bits; the copy must keep that.
- **Below 3.** A score below 3 gives interval -1, repeats 1 and the old ease factor. A score of 3 or more gives the interval and ease factor rounded to two places, and repeats plus one. Rounding is JavaScript's `Math.round(100 x) / 100`.
- **Times.** `card-next-schedule` is now plus `24 × interval` hours, added as whole UTC hours, so the fraction of an hour is dropped. Evidence: the card on `Codex/Skill/Invocation` in the encode garden was reviewed at `2026-06-24T07:28:53.656Z` with interval 11.2 and is due at `2026-07-05T11:28:53.655Z`, which is 268 hours later, not 268.8. Forgotten then overwrites `card-next-schedule` with tomorrow's local midnight: the garden's Forgotten cards reviewed on 2026-04-12 in US Eastern time are due at `2026-04-13T04:00:00.000Z`. `card-last-reviewed` is now. Times are written as `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC.
- **Numbers.** Numbers are written as JavaScript prints them: `-1`, `4`, `11.2`, `2.36`.
- **The property edit.** `insert-properties` writes the six keys in the order interval, repeats, ease factor, next schedule, last reviewed, last score. It replaces a key's value in place when the block has the key. Otherwise it appends the key to the block's property lines, or puts it directly after the title line when the block has no properties.
- **The matrix file.** The matrix lives in memory and is written to `logseq/srs-of-matrix.edn` when a review reaches its last card. It is a map from repeats to a map from ease factor to optimal factor, such as `{1 {2.5 4.4}, 2 {2.6 2.55}}`.
- **The summary block.** At the end of a review opened from a `{{cards}}` block, Logseq inserts a `Summary: …` block after that block.
- **Due cards.** A card is due when its `card-repeats` is missing or below 1, when its `card-next-schedule` is missing or does not parse, or when its `card-next-schedule` is earlier than now. Logseq sorts due cards by the text of `card-next-schedule`, and the SDK already does the same.
- **Card identity.** A card has no id in the file. Logseq finds it by its database id, which the file does not hold.

### Why lsg copies Logseq's scheduler

- A copy of Logseq's scheduler gives each card the same next review date whether codekiln scores it in Neovim or in Logseq Desktop, so the cards already in the garden keep one schedule. A copying mistake would give a card a different date, and the tests replayed from Logseq's own code catch such a mistake.
- A read-only preview would leave every scored review to Logseq.
- A scheduler of lsg's own, such as FSRS, would give a card a different date from the one Logseq gives it, so the garden would hold two disagreeing schedules.
- When Logseq Desktop has the same graph open, it keeps its own copy of the matrix in memory, and lsg cannot read that copy.

## Goals / Non-Goals

**Goals:**

- Review a deck's due cards in Neovim and leave each card with the properties Logseq 0.10.15 would have written for the same score at the same moment.
- Keep `logseq/srs-of-matrix.edn` equal to the matrix Logseq would hold after the same reviews.
- Choose a deck from the garden's `{{cards}}` decks and `All`, each with its due and total counts, and see a clear message when nothing is due.
- Change only the six `card-*` lines of a scored block, and never discard text the reader has not saved.

**Non-Goals:**

- Logseq's preview mode and random mode, which show every card of a deck or shuffle them: [Issue #1430 · Preview and random mode in the Neovim flashcard review](https://github.com/codekiln/logseq-gardener/issues/1430).
- The `Summary: …` block Logseq inserts after a review opened from a `{{cards}}` block: [Issue #1431 · Write Logseq's review summary block after a deck review in Neovim](https://github.com/codekiln/logseq-gardener/issues/1431).
- A book lesson that turns each lesson's recall questions into cards, as [codekiln asked on Issue #1171](https://github.com/codekiln/logseq-gardener/issues/1171#issuecomment-7856937317): [Issue #1433 · Book lesson: review flashcards in LazyVim, and turn recall questions into cards](https://github.com/codekiln/logseq-gardener/issues/1433).

## Decisions

### Copy the scheduler arithmetic exactly, in the SDK

The new module `logseq_gardener_sdk::card_schedule` performs the same floating-point operations in the same order as `srs.cljs`. Rust's `f64` follows the same IEEE 754 rules as JavaScript numbers, so the same operations give the same bits. Rounding uses `(100 x + 0.5).floor() / 100`, which is how JavaScript defines `Math.round`, rather than Rust's `round`, which rounds halves away from zero. The matrix is keyed by exact `f64` values, as ClojureScript compares numbers. Rust's `Display` for `f64` prints the shortest text that reads back as the same number, which matches JavaScript for every value a schedule holds, including `3` for 3.0.

The scheduler takes the moment of review in milliseconds and tomorrow's local midnight as inputs, so tests fix both. The language server's clock supplies them; `clock.rs` gains milliseconds and the UTC time of the next local midnight, found with `mktime` on Unix and the current UTC offset on Windows.

Alternative: put the scheduler in Lua. Rejected by [Turn a Logseq feature into idiomatic LazyVim](../../../.claude/rules/logseq-to-lazyvim.md): an action that writes to the file lives in Rust, so every editor gets it.

### Read the two settings from `config.edn`

`:srs/learning-fraction` and `:srs/initial-interval` are read from `logseq/config.edn` with Logseq's validity checks: a fraction strictly between 0 and 1, and an interval above 0. Anything else falls back to the defaults 0.5 and 4.

### Write the matrix after every score

Logseq writes the matrix when a review reaches its last card, so closing its dialog early loses that review's matrix changes. lsg writes `logseq/srs-of-matrix.edn` after each score, which leaves the matrix that a finished Logseq review would have left. Existing entries keep their order in the file, and new entries go at the end of their inner map, so a reviewed garden's diff shows only the changed numbers. When `logseq/srs-of-matrix.edn` does not parse, `lsg.scoreCard` changes neither the file nor the card and shows a message naming the file. A missing file is an empty matrix.

### Edit the block the way `insert-properties` does

`card_property_edit(text, block_start, first_line, schedule)` returns replacements that change only the six keys. An existing `card-*` line keeps its position and gets the new value. A missing key goes after the block's last property line, or after the title line when the block has none, with the block's continuation indent. A block whose content opens with a code fence, quote, table or Org block gets the properties before that content, as `id_line_edit` already does for `id::`.

### Find the card by file, offset and first line

`lsg.deckCards` answers with each card's file, block offset and first line. `lsg.scoreCard` checks that the block at that offset still has that first line. When the reader has edited the file above the card, it looks for the one block in the file with that first line. When there is none, or more than one, it refuses and names the card, so a score never lands on the wrong block.

### Send the block edit to the editor, and write the matrix directly

The block edit goes through `workspace/applyEdit` with the buffer's version, like `lsg.cycleTask`, so Neovim applies it to the buffer the reader sees. Before scoring, the plugin notes whether the card's file has a buffer and whether that buffer has unsaved changes. After the edit:

- A buffer that had no unsaved changes is written with `:update`.
- A buffer that the edit loaded is written and then unloaded.
- A buffer with unsaved changes keeps the edit unsaved, beside the reader's own changes, and the review window shows a message naming the page.

The language server writes `logseq/srs-of-matrix.edn` itself, because it is not a page the reader edits. The plugin runs `:checktime` on it if it is loaded.

Alternative: the server writes every file directly. Rejected because it would replace a buffer the reader is editing.

### Review in a floating window with Logseq's keys

`<localleader>f` (mnemonic: **f**lashcards, as Logseq's own `g f` goes to flashcards) and `:Lsg cards [deck]` open a picker through `vim.ui.select`, which LazyVim draws with snacks. It lists each `{{cards}}` deck as `query  due/total`, then `All`, in Logseq's `Switch to` order. Choosing a deck, or naming it after `:Lsg cards`, opens a floating window titled with the deck and its due count. The window shows the card's page and parent blocks as a breadcrumb, then its front with the card tag hidden.

The keys are Logseq's own review keys:

- `s` shows the answer, then the clozes.
- `f`, `t` and `r` score the card and move to the next one.
- `q` and `Esc` close the window.

The scoring keys work only once the answer shows, as in Logseq. The window's footer lists the keys available in the current phase. When the chosen deck has no due cards, the plugin opens the window with `No cards due in <deck>`, the deck's total and the earliest next schedule, so the reader knows when to come back. After the last card, the window shows Logseq's finished message.

## Risks / Trade-offs

- [Logseq Desktop open at the same time keeps its matrix in memory and writes it at the end of its next review, replacing what lsg wrote] → The How To and the audit row say to review in one app at a time. Block properties are not affected, because Logseq reloads a changed file.
- [A copying mistake in the arithmetic] → `tests/card_schedule_replay.rs` scores every card history in `crates/logseq-gardener-sdk/tests/fixtures/logseq-srs-0.10.15.json` with lsg's scheduler and compares each result with the one Logseq 0.10.15's own `srs.cljs` functions computed when `experiments/replay-logseq-srs/replay.cljs` ran them. The unit tests in `card_schedule.rs` also score cards from codekiln's public garden and expect the dates Logseq wrote.
- [Logseq Desktop could read or write a schedule differently from the `srs.cljs` functions the script ran] → `mise run parity:flashcards` drives Logseq Desktop 0.10.15 headless on a throwaway graph with an isolated home folder, the way `parity:menu` already does: Logseq reviews cards, Neovim reviews a card, and Logseq reviews it again, and a test checks every schedule and matrix file against lsg's scheduler. It needs the app, so it runs on demand rather than in CI.
- [Daylight saving time on the Forgotten rule] → On Unix, `mktime` applies the operating system's time zone rules, as Logseq does, and a test pins `America/New_York` across its 2026-03-08 clock change. On Windows, lsg adds a day using today's offset from UTC, so a card forgotten on the evening before a clock change comes due an hour early or late. Reading Windows' own time zone rules would close that gap.

## Migration Plan

None. The change adds commands and a key. A garden reviewed only in Logseq is read as before.
