## ADDED Requirements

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
