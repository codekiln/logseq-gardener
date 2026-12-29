## 1. SDK

- [x] 1.1 Find the `:favorites` value, its string entries and the map's end in `logseq/config.edn`, with tests
- [x] 1.2 Plan the edit that adds the page first or removes every matching entry, with tests for a missing setting, a value that is not a vector, other forms in the vector and comments
- [x] 1.3 Add `GardenIndex::favorites`, listing the favorites that name a page

## 2. Language server

- [x] 2.1 Add `lsg.favorites` and `lsg.toggleFavorite`, and a test that covers each page case in the language-server spec and a toggle there and back

## 3. Neovim plugin

- [x] 3.1 Add `:Lsg favorites` and `:Lsg favorites toggle`, the `favorites` key on `\F` and the unset `favorite_toggle` key, saving `logseq/config.edn` after the edit
- [x] 3.2 Add a plugin test that adds a page from the picker, opens a favorite and takes the page out
- [x] 3.3 Add help for the command and keys in `doc/lsg.txt`

## 4. Docs

- [x] 4.1 Update the Favorites row and the Gaps table on the Keyboard Shortcuts audit page
- [x] 4.2 Add `\F` to the How-To on editing a graph, the Neovim cheat sheet and a keymap page
- [x] 4.3 Add today's journal entry
- [x] 4.4 Try it with `mise run nvim:try --garden` on logseq-encode-garden
