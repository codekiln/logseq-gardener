## Context

Logseq Desktop 0.10.15 draws two buttons in the header of every flashcard review, `Toggle preview mode` and `Toggle random mode` ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L657-L695)). Neither has a keyboard shortcut.

- **Preview mode** reviews the deck's whole query result instead of its due cards, and starts again from the first card ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L613), [L674-L675](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L674-L675)). The card view then hides the score buttons and shows `Show answers`, `Show clozes` or `Hide answers` on `s`, `Next` on `n`, and `Reset` with no key, whose tip reads "Reset this card so that you can review it immediately." ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L457-L512)). `Next` moves on without a score, and a preview writes no `Summary: …` block. The header counts `Current/Total` in preview and `Overdue/Total` otherwise.
- **Reset** saves six properties into the block: `card-last-interval:: -1`, `card-repeats:: 0`, `card-ease-factor:: 2.5`, `card-last-reviewed:: nil`, `card-next-schedule:: nil` and `card-last-score:: nil`, in that order ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L115-L122), [L360-L364](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L360-L364)). It leaves the optimal-factor matrix alone, and the card stays on screen.
- **Random mode** passes the cards through `shuffle` before the view draws them ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L702-L703)). Logseq shuffles again on every redraw while keeping its place by number, so a card can come up twice or never in one pass.

The Neovim review window answers Logseq's own keys, `s`, `f`, `t`, `r`, and `q`, as buffer-local keys of a floating window, and gets its cards from `lsg.deckCards`. Scores reach the card through `lsg.scoreCard`, which sends the property edit through the editor so an open buffer with unsaved changes keeps both.

This change decides no page that `lsg` knows, offers, shows or publishes: it reviews the cards a deck already selects, so the page cases of the Logseq parity rule do not apply.

## Goals / Non-Goals

**Goals:**

- Preview a whole deck, step through it with `n`, and reset a card's schedule, writing what Logseq writes.
- Shuffle the cards of a review, in preview or not.
- Give each switch a key a learner can recall from its name.

**Non-Goals:**

- Logseq's `Summary: …` block after a review, which [Issue #1431](https://github.com/codekiln/logseq-gardener/issues/1431) tracks.

## Decisions

### Keys: capital letters switch, lowercase letters answer

The window keeps Logseq's lowercase keys for what a person does to the card in front of them: `s` shows, `n` moves on, `f`, `t` and `r` score. The two switches and Reset take capital letters named for what they do: `P` for Preview, `S` for Shuffle, and `R` for Reset. Logseq gives the switches no key, so the names come from the buttons' tips and icon, the shuffle arrows. The capitals keep each mnemonic without taking a lowercase key that already scores or shows a card, and they make the heavier actions take a deliberate Shift. `R` works only in preview, where Logseq shows the Reset button.

Alternatives: a `<leader>u` toggle, as LazyVim's display switches have, fits a setting that lasts across buffers, but these modes last for one review in one window. A picker of modes costs two steps for a switch.

### Shuffle once, keep the place

Random mode shuffles the cards still to come, once, when it turns on, and puts them back in the deck's order when it turns off. The card on screen and the cards already passed stay where they are. Logseq's reshuffle on every redraw is a side effect of where it calls `shuffle`, so a card can come up twice or not at all. Shuffling once gives the intended result, a pass through every card in a random order.

### Count the card on screen from 1

In preview, Logseq's header shows how many cards came before the one on screen, so its first card reads `0/total` ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L646-L652)). The Neovim title shows the place of the card on screen, `1/total` for the first, which a reader can match to the card without counting.

### Every card from the server, on request

`lsg.deckCards` gains an optional `all`. With it, the server answers every card of the deck in the deck's order, in the same form as due cards, and the same `total`. The plugin asks again when preview turns on or off, so the cards reflect any score or reset given since the window opened. The alternative, always sending both lists, doubles the answer for every review to serve a mode most reviews never use.

### Reset through the editor, as a score is

`lsg.resetCard` takes the same card address as `lsg.scoreCard` and sends the six values through `workspace/applyEdit`, so the plugin's handling of open and unsaved buffers applies unchanged. A key the block lacks is added after its last property line in Logseq's reset order. The server leaves `logseq/srs-of-matrix.edn` alone, as Logseq does.

## Risks / Trade-offs

- [A newer plugin with an older server] → the older server ignores `all` and answers the due cards, and it has no `lsg.resetCard`, so `R` says Reset needs a newer `lsg`.
- [A reader presses `R` by mistake] → Reset works only in preview, where a reader has asked to see every card, and the window says the card was reset. Scoring the card again in a normal review gives it a schedule again.
