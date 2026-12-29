## Why

A person who keeps flashcards in Logseq writes them in two ways: a `{{cards}}` block that gathers a deck, and `{{cloze}}` marks that hide an answer inside a card. Logseq Desktop 0.10.15 offers both from its `/` menu, and a click on a `{{cards}}` block opens a review of that deck ([`srs.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/extensions/srs.cljs#L770-L777)). In Neovim with `lsg`, a person has to remember and type the macro syntax, and reviewing the deck they are looking at means picking it again from a list of every deck. That is the last Partly row of the Flashcards audit that a person meets while writing cards, and [Issue #1432](https://github.com/codekiln/logseq-gardener/issues/1432) asks to close it. The `/` menu already lists Logseq's other built-in commands in Logseq's order, so adding these two follows a path that exists. Opening the deck under the cursor from the key that already opens the deck picker keeps one key to learn for flashcards.

## What Changes

- After `/`, completion offers `Cards` and `Cloze` after `Code block`, as Logseq lists them. `Cards` writes `{{cards }}` and `Cloze` writes `{{cloze }}`, each with the cursor before the closing braces.
- `lsg.cardDecks` takes an optional text document and position, and its answer names the deck of the `{{cards}}` block that holds the position, as `here`.
- `<localleader>f` and `:Lsg cards` with no deck open the review of the deck under the cursor when the cursor is in a `{{cards}}` block, and open the deck picker otherwise.
- The Flashcards audit page, its gap row, lesson 09 of the LazyVim Logseq book and the `\f` keymap page describe the new behavior.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: the `/` commands gain Logseq's `Cards` and `Cloze`.
- `lazyvim-flashcard-review`: `lsg.cardDecks` reports the deck at a position, and choosing a deck opens the deck under the cursor first.

## Impact

- `crates/logseq-gardener-sdk/src/index/slash_commands.rs` and `crates/logseq-gardener-sdk/src/cards.rs`: the two commands and the deck at an offset.
- `crates/logseq-gardener-lsp/src/features/cards.rs`: the optional argument and the `here` field. An older plugin sends no argument and gets the same answer as before; a newer plugin talking to an older server gets no `here` and opens the picker.
- `lua/lsg/cards.lua`: the deck under the cursor.
- Docs: the Flashcards audit page, lesson 09, `lsg/Keymap/Backslash-f`, and the docs journal.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
