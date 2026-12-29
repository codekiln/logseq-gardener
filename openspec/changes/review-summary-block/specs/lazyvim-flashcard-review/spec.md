## MODIFIED Requirements

### Requirement: List decks with their counts

`lsg lsp` SHALL answer `lsg.cardDecks` with each `{{cards}}` deck query of the garden, in the order the SDK lists them, then `All`, each with its due and total counts at the server's current time. It SHALL find cards, decks and due cards with the SDK's rules from `garden-card-decks`. When the argument carries a `textDocument` and a `position`, the answer SHALL also carry `here`: the query of the first `{{cards}}` macro in the own lines of the deepest block that holds the position, written as the deck list writes it, or `All` for a macro with no query. With `here`, the answer SHALL carry `hereBlock`: that block's path, block start and first line, in the form `lsg.scoreCard` takes a card's. `here` and `hereBlock` SHALL be null when that block has no `{{cards}}` macro, when the position is outside every block, or when the document is not a page of the garden. A `{{cards}}` macro in a child block SHALL not count for its parent.

#### Scenario: One deck, and cards outside it
- **WHEN** the fixture garden has a `{{cards [[vim]]}}` deck with 3 cards, 2 of them due, and 5 cards in all, 4 of them due
- **THEN** `lsg.cardDecks` answers `[[vim]]` with `2/3`, then `All` with `4/5`

#### Scenario: Garden without cards
- **WHEN** the garden has no card
- **THEN** `lsg.cardDecks` answers only `All` with `0/0`

#### Scenario: The deck under the cursor
- **WHEN** `lsg.cardDecks` is asked with a position on the line `- Review {{cards [[vim]]}}`
- **THEN** the answer's `here` is `[[vim]]`, and its `hereBlock` gives that line's start and the first line `Review {{cards [[vim]]}}`

#### Scenario: Every card
- **WHEN** `lsg.cardDecks` is asked with a position on the line `- {{cards}}`
- **THEN** the answer's `here` is `All`

#### Scenario: No deck under the cursor
- **WHEN** `lsg.cardDecks` is asked with a position in a block without `{{cards}}`, whose child block holds `{{cards [[vim]]}}`
- **THEN** the answer's `here` and `hereBlock` are null

## ADDED Requirements

### Requirement: Write a review summary from the editor

`lsg lsp` SHALL answer `lsg.writeReviewSummary` for a `{{cards}}` block's path, block start and first line, with a review's card count and its Forgotten, Took a while and Remembered counts, by sending the SDK's summary edit through `workspace/applyEdit` with the open buffer's version, as `lsg.scoreCard` sends a score. The date SHALL be today's journal title in the garden's `:journal/page-title-format`. It SHALL refuse, with a message that names the block, when the SDK refuses the edit, and then change nothing.

#### Scenario: Summary in a closed file
- **WHEN** `lsg.writeReviewSummary` is asked for `{{cards [[vim]]}}` in `pages/Decks.md`, which has no buffer, with 2 cards, 1 Forgotten and 1 Remembered
- **THEN** the editor receives one edit that inserts `Summary: 2 items, 2 review counts [[…]]` with today's journal title under the block, with `Remembered:   1 (50%)` and `Forgotten :   1 (50%)` under it

#### Scenario: Deck block edited away
- **WHEN** the reader deleted the `{{cards}}` block after the review opened
- **THEN** `lsg.writeReviewSummary` refuses and names the block

### Requirement: Write the summary at the end of a deck's review

When a review that `\f` or `:Lsg cards` opened from a `{{cards}}` block scores its last card outside preview mode, the plugin SHALL ask `lsg.writeReviewSummary` for that block, with the number of cards in the review and the scores the server accepted in the window, as Logseq 0.10.15 does at the end of such a review ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L614-L622)). It SHALL then save or leave the block's buffer as it does after a score, and the window SHALL show Logseq's finished message and a line that says the summary was written. A review of a deck named with `:Lsg cards` or chosen in the picker, a review closed before its last card, and a preview SHALL write no summary.

#### Scenario: Review from the deck's line
- **WHEN** the reader presses `\f` on `- {{cards [[later]]}}`, whose one card is due, and scores it Remembered
- **THEN** the page holds a `Summary: 1 items, 1 review counts [[…]]` block under the deck, with `Remembered:   1 (100%)` and `Forgotten :   0 (0%)`, and the window says the summary was written

#### Scenario: Review of a named deck
- **WHEN** the reader runs `:Lsg cards [[vim]]` and scores every due card
- **THEN** no page gains a `Summary:` block
