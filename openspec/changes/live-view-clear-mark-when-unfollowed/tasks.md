## 1. Tests

- [x] 1.1 Add a test to `tests/lsp_live_view.rs` that browsers already subscribed hear `cursor: null` after `lsg.liveCursor` with no arguments, and see it fail
- [x] 1.2 Add a test to `tests/live-view.test.cjs` that `cursor: null` removes the mark, a redraw marks nothing, and the next line marks and scrolls again, and see it fail

## 2. Server and browser

- [x] 2.1 In `site.rs`, send `{"cursor": null}` to every browser when a batch holds `ForgetCursors`, before the batch's cursor lines
- [x] 2.2 In `live.js`, on `cursor: null` remove `block-highlight`, clear the cursor line and forget the last scrolled block

## 3. Check and document

- [ ] 3.1 Try it with `mise run nvim:try`: mark a block, press `<Space>uV`, see the mark go; press it again, see it come back
- [x] 3.2 Update lesson 11's step on turning following off, and keep the How To's sentence true
- [x] 3.3 Check the live view row on the Links and Pages page of Logseq Desktop in Neovim, whose text stays true
