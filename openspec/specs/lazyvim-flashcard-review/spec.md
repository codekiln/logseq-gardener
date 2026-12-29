## Purpose

Define how a reader chooses a `{{cards}}` deck, reviews its due cards and scores them from Neovim with the `lsg` plugin, and how the plugin protects unsaved buffers while it writes the schedule.

## Requirements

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

### Requirement: List a deck's due cards for review

`lsg lsp` SHALL answer `lsg.deckCards` for a deck query, or for `All`, with the deck's due cards in the SDK's due order. When the argument carries `all: true`, it SHALL answer every card of the deck in the deck's order instead. Each card SHALL carry its file, block offset, first line, page title, the text of its parent blocks for a breadcrumb, its front without the card tag and without hidden properties, its children's text, and whether it holds a cloze. The answer SHALL also carry the deck's total and its earliest next schedule among cards that are not due.

#### Scenario: Due order
- **WHEN** a deck holds an unscheduled card and a card due yesterday
- **THEN** the unscheduled card comes first

#### Scenario: Front without the tag
- **WHEN** a card reads `What does zo do? #card`
- **THEN** its front reads `What does zo do?`

#### Scenario: Every card
- **WHEN** `lsg.deckCards` is asked for `[[vim]]` with `all: true`, and the deck holds 3 cards, 2 of them due
- **THEN** the answer holds all 3 cards

### Requirement: Score a card from the editor

`lsg lsp` SHALL answer `lsg.scoreCard` for a card's file, block offset, first line and a score of 1, 3 or 5 by computing the schedule with the SDK, sending the block's property edit through `workspace/applyEdit` with the open buffer's version, and writing `logseq/srs-of-matrix.edn`. The review time SHALL be the server's clock in milliseconds, and the Forgotten time the next local midnight. It SHALL answer with the new `card-next-schedule`. It SHALL refuse, with a message that names the card or the file, when the SDK refuses the edit or the matrix file does not parse, and then change nothing.

#### Scenario: Remembered in a closed file
- **WHEN** a card in a file with no buffer is scored 5
- **THEN** the editor receives one edit to that file's six `card-*` lines and `logseq/srs-of-matrix.edn` holds the new matrix

#### Scenario: Card edited away
- **WHEN** the reader deleted the card after the deck was listed
- **THEN** `lsg.scoreCard` refuses, names the card, and the matrix file is unchanged

### Requirement: Choose a deck in Neovim

The plugin SHALL map `<localleader>f`, with the which-key name `Review flashcards`, in each garden buffer, and SHALL add `:Lsg cards [deck]`, completing the garden's deck queries and `All`. Without a deck, both SHALL ask `lsg.cardDecks` with the cursor's position and open the review of the `here` deck when the answer names one, as a click on a `{{cards}}` block opens its deck in Logseq 0.10.15 ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L697-L700)). Otherwise they SHALL open `vim.ui.select` listing each deck as its query and `due/total`, then `All`. With a deck, `:Lsg cards` SHALL open that deck's review directly.

#### Scenario: Pick a deck
- **WHEN** the reader presses `<localleader>f` in a garden page, on a line without `{{cards}}`
- **THEN** a picker lists `[[vim]]  2/3` and `All  4/5`

#### Scenario: Review the deck under the cursor
- **WHEN** the reader presses `<localleader>f` on the line `- {{cards [[vim]]}}`
- **THEN** the review of `[[vim]]` opens, with no picker

### Requirement: Review cards in a floating window

The review SHALL open a floating window titled with the deck and its count of due cards left. For each card it SHALL show the page and parent blocks as a breadcrumb and the card's front, with each cloze shown as `[...]`, or as `(cue)` when written `{{cloze answer \\ cue}}`. `s` SHALL show the children, and when the card has a cloze, `s` again SHALL reveal each cloze's answer. `f`, `t` and `r` SHALL score 1, 3 and 5, available only once the answer shows, then show the next card and lower the count. `q` and `Esc` SHALL close the window. The footer SHALL list the keys the current phase accepts. After the last card the window SHALL show `Congrats, you've reviewed all the cards for this query, see you next time! 💯`, Logseq's finished message. When the deck has no due card, the window SHALL show `No cards due in <deck>`, the deck's total, and the earliest next schedule.

#### Scenario: Review one card
- **WHEN** the reader opens `[[vim]]`, presses `s`, then `r`
- **THEN** the card's file holds the new `card-*` lines, the title reads one fewer due card, and the next due card shows

#### Scenario: Cloze card
- **WHEN** the card reads `Use {{cloze zo}} to open a fold #card`
- **THEN** the front shows `Use [...] to open a fold`, and the second `s` shows `Use [zo] to open a fold`

#### Scenario: Nothing due
- **WHEN** the reader opens a deck with no due card
- **THEN** the window says `No cards due in` the deck, gives its total and the earliest next schedule, and `q` closes it

### Requirement: Protect the reader's buffers while scoring

Before each score or reset, the plugin SHALL note whether the card's file has a loaded buffer and whether it has unsaved changes. After the edit arrives, a buffer that had none SHALL be written, and a buffer the edit loaded SHALL be written and unloaded. A buffer with unsaved changes SHALL keep the edit unsaved beside the reader's changes, and the review window SHALL show a message that the schedule is saved only when the reader saves that file. The plugin SHALL run `:checktime` on `logseq/srs-of-matrix.edn` when it is loaded.

#### Scenario: Unsaved buffer
- **WHEN** the reader has unsaved changes in the card's page and scores the card
- **THEN** the buffer holds both the reader's changes and the new `card-*` lines, the file on disk is unchanged, and the review window shows a message naming the page

#### Scenario: Clean buffer
- **WHEN** the card's page is open with no unsaved changes and the reader scores the card
- **THEN** the file on disk holds the new `card-*` lines and the buffer has no unsaved changes

### Requirement: Reset a card from the editor

`lsg lsp` SHALL answer `lsg.resetCard` for a card's file, block offset and first line by sending the SDK's reset values through `workspace/applyEdit` with the open buffer's version, as `lsg.scoreCard` sends a score. It SHALL leave `logseq/srs-of-matrix.edn` unchanged. It SHALL refuse, with a message that names the card or the file, when the SDK refuses the edit, and then change nothing.

#### Scenario: Reset in a closed file
- **WHEN** a scheduled card in a file with no buffer is reset
- **THEN** the editor receives one edit that sets the card's six `card-*` lines to the reset values, and the matrix file is unchanged

#### Scenario: Card edited away
- **WHEN** the reader deleted the card after the deck was listed
- **THEN** `lsg.resetCard` refuses and names the card

### Requirement: Preview a deck in the review window

In the review window, `P` SHALL switch preview mode on and off, as Logseq 0.10.15's `Toggle preview mode` button does ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L657-L677)). Each switch SHALL ask `lsg.deckCards` again, with `all: true` for preview, and SHALL start from the first card. In preview, the title SHALL name the deck, the word `preview`, and the place of the shown card among the deck's total. `s` SHALL step through the answers and clozes as in a review and then hide them again, `n` SHALL show the next card without a score, and `R` SHALL reset the shown card with `lsg.resetCard`, keep it on screen and say it was reset. `f`, `t` and `r` SHALL do nothing in preview, and `R` SHALL do nothing outside it. After the last card, `n` SHALL show Logseq's finished message.

#### Scenario: Preview a card that is not due
- **WHEN** the reader opens `[[vim]]`, whose 3 cards include 1 not due, and presses `P`
- **THEN** the window shows the deck's first card, the title reads `preview` with `1/3`, and pressing `n` twice reaches the card that is not due

#### Scenario: Reset in preview
- **WHEN** the reader previews a card scheduled for next week and presses `R`
- **THEN** the card's file holds the reset values, the card stays on screen, and the window says it was reset

#### Scenario: Back to the review
- **WHEN** the reader presses `P` again
- **THEN** the window shows the deck's due cards from the first one, the reset card among them, and `f`, `t` and `r` score again

### Requirement: Shuffle a review in the review window

`S` SHALL switch random mode on and off, in preview or not, as Logseq 0.10.15's `Toggle random mode` button does ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L679-L703)). Turning it on SHALL shuffle the cards after the shown one, once; turning it off SHALL put them back in the order `lsg.deckCards` gave. The shown card and the cards already passed SHALL keep their places. Random mode SHALL stay on when preview mode switches, and the title SHALL say `shuffled` while it is on.

#### Scenario: Shuffle the rest
- **WHEN** the reader is on the first card of a review and presses `S`
- **THEN** the first card stays on screen, the title says `shuffled`, and each other due card still comes up exactly once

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
