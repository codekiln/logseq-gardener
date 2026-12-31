## 1. Write the blocks in `lsg lsp`

- [x] 1.1 Add `blocks::paste`, which reads pasted text into blocks with depths, as the design's parsing decision says, and places them next to the edited block as `paste-blocks` does, returning the new page and the last pasted block's line
- [x] 1.2 Unit-test `blocks::paste` for an outline, paragraphs, an empty block, a block with children, a collapsed block, headings, `*` and `+` markers, a code fence, text before the first bullet, `\r\n` and indentation with spaces
- [x] 1.3 Accept `action: "paste"` with the pasted text in `rest` in `http.rs`, and dispatch it in `mod.rs`, answering the last pasted block's line

## 2. Paste in the browser

- [x] 2.1 In `live.js`, on a paste in the block editor outside a code fence, test the plain text with Logseq's two tests; when either passes, stop the default paste and send `paste` with the editor's text and the pasted text, and open the next editor at the end of the block the answer names
- [x] 2.2 Add a check to `.mise/tasks/live/editor-browser-test.py` and a test in `tests/lsp_live_view.rs` that sends a paste edit and checks one `workspace/applyEdit` and the answered line

## 3. Try it and document it

- [x] 3.1 Try pasting an outline, paragraphs and a line with `mise run nvim:try --lua` and Chromium; the one-edit check stays with the Rust test, since headless Neovim joins every change made in one Lua call into one undo step
- [x] 3.2 Update the outline-editing page under `lsg/Ref/Logseq-Desktop-in-Neovim`, the How-To `lsg/How-To/See-a-Page-Live-in-a-Browser` and the book's live-view lesson
- [x] 3.3 Add the journal entry and the Changelog bullet
