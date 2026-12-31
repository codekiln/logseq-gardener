## 1. Browser

- [ ] 1.1 In `live.js`, on `Up` and `Down` with no modifier, collapse a selection to its start or end, and on the first or last visual row send the text and open the editor of the previous or next shown block of the page's own outline, at Logseq's column
- [ ] 1.2 With no block there, put the caret at the start or the end of the text

## 2. Tests

- [ ] 2.1 Add `mise run live:editor-browser-test`, which plays Neovim with `lsg lsp` and checks each scenario in Chromium, and run it in CI

## 3. Docs and try

- [ ] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit row for moving between blocks
- [ ] 3.2 Journal entry file and Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
