## MODIFIED Requirements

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

### Requirement: Protect the reader's buffers while scoring

Before each score or reset, the plugin SHALL note whether the card's file has a loaded buffer and whether it has unsaved changes. After the edit arrives, a buffer that had none SHALL be written, and a buffer the edit loaded SHALL be written and unloaded. A buffer with unsaved changes SHALL keep the edit unsaved beside the reader's changes, and the review window SHALL show a message that the schedule is saved only when the reader saves that file. The plugin SHALL run `:checktime` on `logseq/srs-of-matrix.edn` when it is loaded.

#### Scenario: Unsaved buffer
- **WHEN** the reader has unsaved changes in the card's page and scores the card
- **THEN** the buffer holds both the reader's changes and the new `card-*` lines, the file on disk is unchanged, and the review window shows a message naming the page

#### Scenario: Clean buffer
- **WHEN** the card's page is open with no unsaved changes and the reader scores the card
- **THEN** the file on disk holds the new `card-*` lines and the buffer has no unsaved changes

## ADDED Requirements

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
