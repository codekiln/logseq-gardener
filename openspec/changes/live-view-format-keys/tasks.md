## 1. Browser

- [x] 1.1 In `live.js`, map `Mod+B`, `Mod+I`, `Mod+Shift+H`, `Mod+Shift+S` and `Mod+L` in the block editor, with `Mod` decided as the undo keys decide it
- [x] 1.2 Wrap, unwrap and write empty markers as Logseq's `format-text!` does, trimming spaces at the selection's ends, and leave the caret or selection where Logseq leaves it
- [x] 1.3 Write `[text]()`, `[](link)` or `[]()` as Logseq's `html-link-format!` does

## 2. Tests

- [x] 2.1 Add `mise run live:format-browser-test`, which checks each scenario in Chromium with `lsg lsp`, and run it in CI

## 3. Docs and try

- [x] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the audit rows for the formatting keys
- [x] 3.2 Journal entry file and Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
