## 1. Draw the color

- [x] 1.1 Read `background-color::` into `OutlineBlock` in `outline.rs`, with a unit test
- [x] 1.2 Draw the class and style in `render.rs`'s `heading_content` for outline blocks, dropping values that can't be colors, with tests for a built-in color, a hex value, a heading and a refused value
- [x] 1.3 Give each built-in color Logseq's light and dark values through `light-dark()`, and Logseq's `px-1` padding, in the colored line's style

## 2. Set the color from the live view

- [x] 2.1 Add `blocks::color_all` with unit tests, and the `background-color` action in `http.rs` and `mod.rs`
- [x] 2.2 Test the action end to end in `tests/lsp_live_view.rs`
- [x] 2.3 Draw the color row in `live.js` and `live.css` above the heading row, with keyboard moves
- [x] 2.4 Check the row in `mise run live:block-menu-browser-test`

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit's block menu row
- [x] 3.2 Journal entry file and Changelog bullet
- [x] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
