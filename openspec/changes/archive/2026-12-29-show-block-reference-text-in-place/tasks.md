## 1. Hide the reference

- [x] 1.1 In `lua/lsg/hints.lua`, find each hint that follows a block reference outside an embed, leave it where the server puts it, and return the range to hide with it
- [x] 1.2 Draw the ranges as `conceal` extmarks in the handler, and clear them with a decoration provider while inlay hints are off for the buffer

## 2. Tests

- [x] 2.1 Update `tests/nvim/zen.lua`: the reference line off the cursor shows the text without the uuid and wraps at its words, the cursor's line shows the uuid, and turning hints off shows the uuid
- [x] 2.2 Check a broken reference keeps its id and test `place` on a reference with and without a space before it

## 3. Docs

- [x] 3.1 Update the "Read a referenced block in place" row on the Block References and Embeds audit page, delete the #1855 gap row, and check the Features table on Logseq-Desktop-in-Neovim
- [x] 3.2 Update Rendering in Neovim and step 14 of the How To on editing a graph in Neovim
- [x] 3.3 Update any book lesson that describes the grey text after a block reference, checked against the Feedback Ledger and `book-style.md`
- [x] 3.4 Add the docs journal entry
