## 1. The view

- [x] 1.1 Make the view an `acwrite` buffer with a mark on each journal's title and on the first line after its text, and find a line's place from the marks
- [x] 1.2 Write changed journals on `:w` through each file's buffer, refusing an edit outside a journal and a journal changed since the view drew it
- [x] 1.3 Keep unsaved edits: no redraw on coming back and no loading of more journals until a save
- [x] 1.4 Attach `lsg lsp` and the outline keys to the view, and keep the view's own keys after them

## 2. Checks

- [x] 2.1 Extend `mise run lsp:nvim-check`: a line written under today's journal, a new journal file, a refused reference edit and completion in the view
- [x] 2.2 Try it with `mise run nvim:try --garden logseq-encode-garden`

## 3. Docs

- [x] 3.1 Update the Journals audit row and gap table, the feature index, How-To step 12, the `\ja` key page and the cheat sheet, and generate `doc/lsg.txt`
- [x] 3.2 Add the docs journal entry
