## ADDED Requirements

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
