## Purpose

Define how the SDK selects flashcards and `{{cards}}` decks, decides which cards are due at a given time, and hides the card scheduling properties, so the publisher, CLI and language server answer deck questions the same way.

## Requirements

### Requirement: Select cards in the SDK

The SDK SHALL return as cards the blocks of selected visible documents whose references include the page `card`, in any case and written as `#card`, `#[[card]]`, `[[card]]` or `[[Card]]`, ignoring code blocks and inline code. Each card SHALL carry its block, page, ancestors and children, and its schedule from `card-repeats`, `card-next-schedule`, `card-last-interval`, `card-ease-factor`, `card-last-reviewed` and `card-last-score`. Withheld sources SHALL contribute no cards.

#### Scenario: Encode garden cards
- **WHEN** the SDK selects cards over the encode garden at commit `083106d`
- **THEN** it returns 432 cards and none from code

#### Scenario: Capitalised reference
- **WHEN** a block on `tmux/Keyshort/Copy Mode` contains `[[Card]]`
- **THEN** that block is a card

### Requirement: Select decks with the shared query evaluator

The SDK SHALL list the argument of every `{{cards}}` macro in the selected documents as a deck query, treating an empty argument as `All` and a bare name as a page reference. It SHALL select a deck's cards by evaluating `(and <deck query> [[card]])` with the SDK query evaluator, and `All` as every card.

#### Scenario: Path references
- **WHEN** the SDK selects the deck `[[yazi]]` over the encode garden at commit `083106d`
- **THEN** it holds 18 cards, including cards under a parent block tagged `[[yazi]]`

#### Scenario: Combined deck
- **WHEN** the SDK selects `(and [[tmux]] (not [[oh-my-tmux]]))` over the same garden
- **THEN** it holds 71 cards

#### Scenario: Deck list
- **WHEN** the SDK lists the encode garden's deck queries
- **THEN** it returns 29 queries

### Requirement: Order and count due cards for a given time

Given a time, the SDK SHALL treat a card as due when it has no `card-repeats` or fewer than 1, no `card-next-schedule`, or a `card-next-schedule` before that time. It SHALL order a deck's due cards by the `card-next-schedule` text with unscheduled cards first, keeping cards with equal text in page-title then outline order, and SHALL give each deck's due and total counts.

#### Scenario: Counts on a date
- **WHEN** the SDK counts decks over the encode garden at commit `083106d` for 2026-10-27T04:33Z
- **THEN** `All` is `430/432`, `[[VSCode]]` is `71/73`, `(and [[VSCode/Keyshort/Git]] )` is `9/10`, `[[yazi]]` is `18/18`, and the first due card of `All` is the first unscheduled card in page-title order, on `1Password/Quick Access`

### Requirement: Hide the scheduling properties everywhere

The SDK SHALL treat `card-last-interval`, `card-repeats`, `card-ease-factor`, `card-next-schedule`, `card-last-reviewed` and `card-last-score` as hidden built-in properties, so no page, reference, embed, search record or review shows them, whatever other block properties are shown.

#### Scenario: Whole-garden build
- **WHEN** the encode garden is published
- **THEN** no published HTML shows any of the six `card-*` keys as visible text

### Requirement: Schedule a scored card as Logseq 0.10.15 does

Given a card's schedule, a score of 1, 3 or 5, the moment of review, the UTC time of the next local midnight, the optimal-factor matrix and the garden's `:srs/learning-fraction` and `:srs/initial-interval` settings, the SDK SHALL compute the six `card-*` values and the next matrix that [Logseq 0.10.15's `srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs) computes. It SHALL use the same floating-point operations in the same order, JavaScript's `Math.round` for two-place rounding, and exact number keys in the matrix. A card with no schedule SHALL start at interval -1, repeats 0 and ease factor 2.5. A score below 3 SHALL give interval -1, repeats 1, the old ease factor, and a next schedule at the next local midnight. A score of 3 or more SHALL give the next schedule as the moment of review plus `24 × interval` whole hours, dropping any fraction of an hour. Times SHALL be written as `YYYY-MM-DDTHH:MM:SS.mmmZ` in UTC, and numbers as JavaScript prints them. A learning fraction outside the range 0 to 1, exclusive, SHALL be read as 0.5, and an initial interval of 0 or less as 4.

#### Scenario: First Remembered
- **WHEN** a card with no schedule is scored 5 at `2026-12-21T15:00:00.000Z` with an empty matrix and default settings
- **THEN** the values are interval `4`, repeats `1`, ease factor `2.6`, next schedule `2026-12-25T15:00:00.000Z`, last reviewed `2026-12-21T15:00:00.000Z` and last score `5`, and the matrix is `{0 {2.5 4.14}}`

#### Scenario: Fraction of an hour dropped
- **WHEN** a card with repeats 2, interval 4 and ease factor 2.7 is scored 5 with an empty matrix, so its new interval is 11.2
- **THEN** its next schedule is 268 hours after the moment of review

#### Scenario: Forgotten
- **WHEN** a card with repeats 3 and ease factor 2.36 is scored 1 at `2026-04-12T08:33:28.864Z` in the `America/New_York` time zone
- **THEN** the values are interval `-1`, repeats `1`, ease factor `2.36`, next schedule `2026-04-13T04:00:00.000Z`, last reviewed `2026-04-12T08:33:28.864Z` and last score `1`

#### Scenario: Replayed from Logseq's source
- **WHEN** the SDK scores each card history in `logseq-srs-0.10.15.json`, the test cases `replay.cljs` recorded from Logseq 0.10.15's `srs.cljs`
- **THEN** each interval, repeats count, ease factor and matrix equals the test case's

#### Scenario: Settings from config.edn
- **WHEN** `logseq/config.edn` sets `:srs/initial-interval 2` and `:srs/learning-fraction 1.5`
- **THEN** a new card scored 5 gets interval `2`, and the matrix update uses the fraction 0.5

### Requirement: Write a schedule into a card block as Logseq does

The SDK SHALL turn a schedule into replacements of a card block's text that change only its six `card-*` property lines, as Logseq's `insert-properties` does. A key the block already has SHALL keep its line and get the new value. Missing keys SHALL follow the block's last property line, or the title line when the block has no properties, in the order interval, repeats, ease factor, next schedule, last reviewed, last score, with the block's continuation indent. A block whose content opens with a code fence, quote, table or Org block SHALL get the lines before that content. The SDK SHALL edit the block at the given offset when that block starts with the given first line. Otherwise it SHALL edit the one block of the file that starts with that line, and SHALL refuse when no block or more than one block does.

#### Scenario: Card with an id
- **WHEN** the block `- What does zo do? #card` with the property `id:: 6763…` and a child answer is scored for the first time
- **THEN** the six lines follow `id::` at the block's indent, and the title, `id::` and the child are unchanged

#### Scenario: Card already scored
- **WHEN** a block with all six `card-*` lines is scored again
- **THEN** each line keeps its position and only the values change

#### Scenario: Moved card
- **WHEN** the reader added a block above the card after the deck was listed
- **THEN** the edit finds the card by its first line and writes it there

#### Scenario: Duplicate first line
- **WHEN** the block at the offset changed and two blocks of the file have the card's first line
- **THEN** the SDK refuses the edit and names the card

### Requirement: Keep the optimal-factor matrix file

The SDK SHALL read `logseq/srs-of-matrix.edn` as Logseq's map from repeats to ease factor to optimal factor, treat a missing file as an empty matrix, and write an updated matrix that keeps existing entries in their order and adds new entries at the end of their inner map, with numbers printed as JavaScript prints them. It SHALL refuse to score when the file exists and does not parse.

#### Scenario: Encode garden matrix
- **WHEN** the SDK reads the encode garden's matrix `{0 {2.5 0.51}, 1 {2.5 0.56, 2.36 3.94, …}}`, updates `[1 2.36]` and writes it
- **THEN** the text differs from the original only in that one value

#### Scenario: Unreadable matrix
- **WHEN** the matrix file holds `{1 {2.5`
- **THEN** scoring fails with a message naming the file, and the file is unchanged

### Requirement: Reset a card's schedule as Logseq 0.10.15 does

The SDK SHALL give the six values that [Logseq 0.10.15's `reset-block-card-properties!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L115-L122) writes: `card-last-interval` `-1`, `card-repeats` `0`, `card-ease-factor` `2.5`, `card-last-reviewed` `nil`, `card-next-schedule` `nil` and `card-last-score` `nil`, in that order. Written into a card block as a schedule is written, a key the block lacks SHALL follow its last property line in that order. A reset card SHALL be due at any time, and the reset SHALL leave the optimal-factor matrix unchanged.

#### Scenario: Reset a scheduled card
- **WHEN** a card with all six `card-*` lines, scheduled for next week, is reset
- **THEN** each of its six lines keeps its place with the reset value, and the card is due now

#### Scenario: Reset a card with no schedule
- **WHEN** the block `- Q #card` with no properties is reset
- **THEN** it gains the lines `card-last-interval:: -1`, `card-repeats:: 0`, `card-ease-factor:: 2.5`, `card-last-reviewed:: nil`, `card-next-schedule:: nil` and `card-last-score:: nil`, in that order, after its title

### Requirement: List every card of a deck for review

Besides a deck's due cards, the SDK SHALL give every card the deck selects, due or not, in the deck's index order, each in the same review form as a due card, with the deck's total.

#### Scenario: A deck with a card not due
- **WHEN** a deck holds an unscheduled card and a card scheduled for next week
- **THEN** its due cards are the unscheduled card, and its every card list holds both

### Requirement: Write a review summary under a deck block as Logseq 0.10.15 does

The SDK SHALL give the text of the summary that [Logseq 0.10.15's `operation-card-info-summary!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L366-L383) writes for a review's card count N, its Forgotten, Took a while and Remembered counts, and today's journal title: a block `Summary: N items, M review counts [[title]]`, where M is the sum of the three counts, with the children `Remembered:   R (P%)` and `Forgotten :   F (P%)`. R SHALL be the Took a while and Remembered counts together, F the Forgotten count, and each percentage `100 × count / M` with its fraction dropped. The SDK SHALL give the edit that inserts the summary as the first child of the block that starts at a given offset with a given first line, found as a card's block is found, before any children the block has. The summary SHALL take the indentation of the block's first child, or the block's own indentation and a tab when it has none, and its children one level more, by the step from the block to its first child. It SHALL refuse, changing nothing, when no block has that first line, or when the block moved and more than one block has it.

#### Scenario: A deck with no children
- **WHEN** the summary for 3 cards, with 1 Forgotten, 0 Took a while and 2 Remembered, on the day titled `Dec 29th, 2026`, is written under `- {{cards [[vim]]}}`
- **THEN** the block is followed by `\t- Summary: 3 items, 3 review counts [[Dec 29th, 2026]]`, `\t\t- Remembered:   2 (66%)` and `\t\t- Forgotten :   1 (33%)`

#### Scenario: A deck with a summary already
- **WHEN** the block `- {{cards [[vim]]}}` already has a child `Summary: …` block, and a new summary is written
- **THEN** the new summary is the block's first child, and the earlier one follows it unchanged

#### Scenario: Deck block gone
- **WHEN** no block of the file has the first line `{{cards [[vim]]}}`
- **THEN** the SDK refuses and names the block
