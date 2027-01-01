## 1. Read an empty buffer as one empty block

- [x] 1.1 Add a helper in `blocks.rs` that returns `-`, with the buffer's trailing newline, for text that holds only whitespace, and the text itself otherwise, with unit tests
- [x] 1.2 Use it in the block text request, completion and the edit planner in `mod.rs`, diffing the planned text against the real buffer
- [x] 1.3 Use it in `site.rs` when the live view renders a page from its buffer, and mark the outline of a page drawn this way

## 2. Show the hint

- [x] 2.1 Show "Click here to edit..." in the empty block with `live.css`

## 3. Tests and trial

- [x] 3.1 Test an edit, an Enter and the render of an empty buffer
- [ ] 3.2 Try it with `mise run nvim:try` on a copy of a garden: delete every block from the browser, empty the buffer with `ggdG`, and write a block again

## 4. Docs

- [ ] 4.1 Update the live view How-To and the audit row for deleting blocks
- [ ] 4.2 Write the journal entry file and the pull request's Changelog bullet
