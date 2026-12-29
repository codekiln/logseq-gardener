## Context

Logseq Desktop 0.10.15 writes a review summary in `operation-card-info-summary!` ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L366-L383)):

- **When.** The review calls it when the last card is scored, and only outside preview mode ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L396-L404), [L617-L622](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L617-L622)). It writes nothing without a `card-query-block`, the block that holds the `{{cards}}` macro ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L614)). The review of all cards that `g f` opens has no such block, so it writes no summary. A review closed before its last card writes none either.
- **Where.** `insert-block-tree-after-target` with `sibling?` false inserts the summary as the first child of the `{{cards}}` block, before any children it already has ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L2115-L2123)). Each later review adds another summary at the top.
- **What.** The block reads `Summary: N items, M review counts [[date]]`, where N is the number of cards in the review, M the number of scores given, and the date today's journal title ([`date.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/date.cljs#L108-L110)). It has two children, `Remembered:   R (P%)` and `Forgotten :   F (P%)`, with the spacing as written. R counts the scores 5 and 3, Remembered and Took a while to recall; F counts the score 1. The percentage is `100 × count / M`, formatted with `%d`, which Closure's `goog.string.format` truncates through `parseInt` ([`stringformat.js`](https://github.com/google/closure-library/blob/master/closure/goog/string/stringformat.js#L206-L212)): 2 of 3 is `66%`.

The Neovim review opens a deck's review from its `{{cards}}` line with `\f` or a bare `:Lsg cards`, through `lsg.cardDecks`, whose `here` names the deck under the cursor. `:Lsg cards [[x]]` and the picker name a deck without a block, as `g f` does in Logseq. Scores reach the card through `lsg.scoreCard`, which sends its edit through `workspace/applyEdit`, and the plugin then saves or leaves the card's buffer.

This change decides no page that `lsg` knows, offers, shows or publishes. It writes a block that links today's journal, as Logseq does, so the journal page exists through the link, by the rule Logseq already follows for any link. The page cases of the Logseq parity rule do not apply.

## Goals / Non-Goals

**Goals:**

- Write the summary Logseq writes, where and when Logseq writes it, so a garden reviewed in both apps keeps one record.
- Keep the write in `lsg lsp`, so every editor gets it, and keep the reader's unsaved changes safe, as a score does.

**Non-Goals:**

- A setting that turns the summary off. codekiln has asked for no difference from Logseq here, and Logseq has no such setting.

## Decisions

### Write the summary only for a review opened from a `{{cards}}` block

The plugin writes the summary when the review knows its `{{cards}}` block: when `\f` or a bare `:Lsg cards` opened it on that block's line. A deck named on the command line or chosen in the picker has no block, as Logseq's `g f` review has none, and writes nothing. The alternative, finding the first `{{cards}}` block that names the deck, guesses when a garden has two blocks for the same deck.

### Find the block by its address, as a card is found

`lsg.cardDecks` answers `hereBlock`, the path, block start and first line of the `{{cards}}` block under the cursor, beside `here`. `lsg.writeReviewSummary` takes that address with the review's counts, finds the block as `lsg.scoreCard` finds a card, at its start when its first line still matches and otherwise by its first line alone, and refuses when the block is gone or ambiguous. Each score writes `card-` lines, so a deck below its cards in the same file moves during the review. The plugin keeps a Neovim extmark on the deck's line and sends the line's offset as it is when the review ends, so the block is found at its new place even when another block has the same first line. The server formats the text and today's journal title from the garden's `:journal/page-title-format`, so every editor writes the same text.

### Count what the review saw

The plugin counts each score the server accepted: Forgotten, Took a while and Remembered. N is the number of cards the review held when its last card was scored, as Logseq counts its `review-cards`. The counts last as long as the review window, across a switch into preview and back, since Logseq keeps its review records in the same component across that switch.

### Indent the summary as the block's children are indented

The summary takes the indentation of the block's first child when it has one, and otherwise the block's own indentation plus a tab, Logseq's default. Its two children go one level deeper, by the step from the block to its first child, so a garden indented with spaces stays indented with spaces.

### Save the block's page as a score saves the card's page

The plugin notes whether the `{{cards}}` block's file has a loaded buffer and unsaved changes before it asks for the summary, and after the edit it saves, unloads or leaves the buffer as it does after a score. The finished message stays on screen, and the window adds a line that the summary was written under the deck.

## Risks / Trade-offs

- [Logseq's card list can change during a review] → Logseq counts N from the card list at its last redraw. The Neovim review loads its list once, so N is the number of cards the review loaded. The two agree for a review that runs from start to finish.
- [A reader who reviews often fills the deck block with summaries] → Logseq does the same, and the summaries are ordinary blocks a reader can fold or delete.
- [A newer plugin with an older server] → the older server sends no `hereBlock`, so the plugin writes no summary, and the review works as before.
