## 1. Palette

- [ ] 1.1 Expose `site/fuzzy.js` from the SDK and put it into the live view's script at the `// __LSG_FUZZY__` marker
- [ ] 1.2 In `live.js`, keep one list of commands with Logseq's ids, names, keys and the places they act
- [ ] 1.3 Open the palette with `Mod+Shift+P`, filter with the fuzzy score, move with Up and Down, run with Enter or a click, close with Escape, and keep the block editor open behind it
- [ ] 1.4 Style the palette in `live.css`

## 2. Tests

- [ ] 2.1 Add `mise run live:palette-browser-test`, which checks the scenarios in Chromium, and run it in CI
- [ ] 2.2 Node test that the command list holds Logseq's names and keys

## 3. Docs and try

- [ ] 3.1 Update `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Search commands row of the audit
- [ ] 3.2 Journal entry file and Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden, driving the browser
