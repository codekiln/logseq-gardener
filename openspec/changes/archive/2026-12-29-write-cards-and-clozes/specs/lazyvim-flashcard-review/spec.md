## MODIFIED Requirements

### Requirement: List decks with their counts

`lsg lsp` SHALL answer `lsg.cardDecks` with each `{{cards}}` deck query of the garden, in the order the SDK lists them, then `All`, each with its due and total counts at the server's current time. It SHALL find cards, decks and due cards with the SDK's rules from `garden-card-decks`. When the argument carries a `textDocument` and a `position`, the answer SHALL also carry `here`: the query of the first `{{cards}}` macro in the own lines of the deepest block that holds the position, written as the deck list writes it, or `All` for a macro with no query. `here` SHALL be null when that block has no `{{cards}}` macro, when the position is outside every block, or when the document is not a page of the garden. A `{{cards}}` macro in a child block SHALL not count for its parent.

#### Scenario: One deck, and cards outside it
- **WHEN** the fixture garden has a `{{cards [[vim]]}}` deck with 3 cards, 2 of them due, and 5 cards in all, 4 of them due
- **THEN** `lsg.cardDecks` answers `[[vim]]` with `2/3`, then `All` with `4/5`

#### Scenario: Garden without cards
- **WHEN** the garden has no card
- **THEN** `lsg.cardDecks` answers only `All` with `0/0`

#### Scenario: The deck under the cursor
- **WHEN** `lsg.cardDecks` is asked with a position on the line `- Review {{cards [[vim]]}}`
- **THEN** the answer's `here` is `[[vim]]`

#### Scenario: Every card
- **WHEN** `lsg.cardDecks` is asked with a position on the line `- {{cards}}`
- **THEN** the answer's `here` is `All`

#### Scenario: No deck under the cursor
- **WHEN** `lsg.cardDecks` is asked with a position in a block without `{{cards}}`, whose child block holds `{{cards [[vim]]}}`
- **THEN** the answer's `here` is null

### Requirement: Choose a deck in Neovim

The plugin SHALL map `<localleader>f`, with the which-key name `Review flashcards`, in each garden buffer, and SHALL add `:Lsg cards [deck]`, completing the garden's deck queries and `All`. Without a deck, both SHALL ask `lsg.cardDecks` with the cursor's position and open the review of the `here` deck when the answer names one, as a click on a `{{cards}}` block opens its deck in Logseq 0.10.15 ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L697-L700)). Otherwise they SHALL open `vim.ui.select` listing each deck as its query and `due/total`, then `All`. With a deck, `:Lsg cards` SHALL open that deck's review directly.

#### Scenario: Pick a deck
- **WHEN** the reader presses `<localleader>f` in a garden page, on a line without `{{cards}}`
- **THEN** a picker lists `[[vim]]  2/3` and `All  4/5`

#### Scenario: Review the deck under the cursor
- **WHEN** the reader presses `<localleader>f` on the line `- {{cards [[vim]]}}`
- **THEN** the review of `[[vim]]` opens, with no picker
