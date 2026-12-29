## ADDED Requirements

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
