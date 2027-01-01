## 1. Draw the color

- [ ] 1.1 Read `background-color::` into `OutlineBlock` in `outline.rs`, with a unit test
- [ ] 1.2 Draw the class and style in `render.rs`'s `heading_content` for outline blocks, dropping values that can't be colors, with tests for a built-in color, a hex value, a heading and a refused value
- [ ] 1.3 Define `--ls-highlight-color-*` for both themes in `site/outline.css`

## 2. Set the color from the live view

- [ ] 2.1 Add `blocks::color_all` with unit tests, and the `background-color` action in `http.rs` and `mod.rs`
- [ ] 2.2 Test the action end to end in `tests/lsp_live_view.rs`
- [ ] 2.3 Draw the color row in `live.js` and `live.css` above the heading row, with keyboard moves
- [ ] 2.4 Check the row in `mise run live:block-menu-browser-test`

## 3. Docs and try

- [ ] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit's block menu row
- [ ] 3.2 Journal entry file and Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
