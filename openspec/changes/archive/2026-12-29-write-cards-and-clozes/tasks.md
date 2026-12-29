## 1. Slash commands

- [x] 1.1 Add `Cards` (`{{cards }}`) and `Cloze` (`{{cloze }}`) after `Code block` in the SDK's `/` commands, with the cursor before `}}`, and cite `srs.cljs` at the 0.10.15 tag
- [x] 1.2 Test the order after a bare `/`, the `Cards` snippet and the `Cloze` text inside a line

## 2. Deck under the cursor

- [x] 2.1 Add an SDK function that answers the first `{{cards}}` query in the own lines of the deepest block at an offset, `All` for an empty query
- [x] 2.2 Let `lsg.cardDecks` take `textDocument` and `position` and answer `here`, null when there is no deck
- [x] 2.3 Test `here` for a deck, for `{{cards}}`, for a parent whose child holds the deck, and with no position
- [x] 2.4 Make `<localleader>f` and `:Lsg cards` with no deck send the cursor's position and review `here` when the answer names a deck, and open the picker otherwise
- [x] 2.5 Test the plugin in `tests/nvim/cards.lua`: the key on a `{{cards}}` line opens the review without a picker

## 3. Docs

- [x] 3.1 Update the Flashcards audit row, its Learn it link, and delete the gap row for issue #1432
- [x] 3.2 Update lesson 09 of the LazyVim Logseq book and the `lsg/Keymap/Backslash-f` page, checked against the Feedback Ledger and `book-style.md`
- [x] 3.3 Add the docs journal entry
- [x] 3.4 Try it with `mise run nvim:try` on a copy of a garden
