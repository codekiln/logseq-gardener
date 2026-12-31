## 1. Server

- [ ] 1.1 Add `blocks::remove_all`, which removes several blocks with their children, with unit tests for a run, a selected child of a selected block, and a line that starts no block
- [ ] 1.2 Read `lines` in the edit body and carry it in `EditAction::Remove`; remove them in one change in `edit`
- [ ] 1.3 Test in `tests/lsp_live_view.rs` that a `remove` with `lines` sends one `workspace/applyEdit` and lands

## 2. Browser

- [ ] 2.1 Keep the selection in `live.js`: select, extend and shrink with Shift+Up and Shift+Down, Shift+click a range, clear, and draw the `selected` class
- [ ] 2.2 Escape and Shift+Up or Shift+Down at the edge of the text select the edited block after its text settles
- [ ] 2.3 Enter opens the last selected block at its end; Backspace and Delete send one `remove` with `lines`, then open the block above at its end
- [ ] 2.4 Carry the selection across a redraw through the patch's pairs, and by path after a whole redraw
- [ ] 2.5 Style `.selected` in `live.css`
- [ ] 2.6 Add tests to `tests/live-view.test.cjs` for the requests the keys send
- [ ] 2.7 Try it in Chromium with `mise run nvim:try`

## 3. Docs

- [ ] 3.1 Update the block selection rows of the Logseq Desktop in Neovim audit, the live view How-To and lesson 11
- [ ] 3.2 Add the journal entry
