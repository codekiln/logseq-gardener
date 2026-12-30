## 1. Server

- [x] 1.1 Add `GardenIndex::linked_references`, built on `reference_blocks`, with each block's lines as its page holds them, a nested block shown once, and a journal with no file answered by its date
- [x] 1.2 Add the `lsg.linkedReferences` command and offer it in the server's capabilities

## 2. Neovim

- [x] 2.1 Move the query view's drawing, saving and `<CR>` into `lua/lsg/blocks_view.lua`, and build `\qe` on it
- [x] 2.2 Add `lua/lsg/linked.lua`: the split below the page, the title line, and moving to an open view
- [x] 2.3 Add the `\L` key with its which-key name and `:Lsg linked`

## 3. Checks

- [x] 3.1 SDK tests for the blocks, their order, an alias, a tag, a property value, a nested block and a journal with no file
- [x] 3.2 An LSP test of `lsg.linkedReferences`
- [x] 3.3 A Neovim check: open, save, a block leaving, a refused title, `<CR>` and the key again
- [ ] 3.4 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, on a page with many journal references

## 4. Docs

- [ ] 4.1 Update the Links and Pages audit row, remove its gap, and check the Features table
- [ ] 4.2 Add the `\L` key page, the How-To entry and the cheat sheet row, and generate `doc/lsg.txt`
- [ ] 4.3 Add `\L` to lesson 03 of the book, checked against the Feedback Ledger and `book-style.md`
- [ ] 4.4 Add the docs journal entry
