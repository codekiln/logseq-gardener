## 1. Host

- [ ] 1.1 In `live/host.mjs`, add `registerUIItem` and `provideModel` through `extend`: Logseq's wrappers, ordering by key, the keyed replace, removal by empty template, remover and `state.commands`, the sanitizer, and the event listeners that call the model
- [ ] 1.2 Draw the toolbar container before More and the pagebar container after `main > h1`, put the pagebar container back after a whole redraw, and hide it while zoomed, with styles in `live.css`

## 2. Checks in Chromium

- [ ] 2.1 In `live:plugin-browser-test`, garden plugins register items: header placement before More, pagebar beside the title, order by key, keyed replace, two plugins with one key, empty template, remover, dropped script and handler, a click that runs the model with the event, a missing or throwing function, prevent default, items after a change from Neovim and after a whole redraw, pagebar hidden while zoomed, and a failed `setup`
- [ ] 2.2 The published-site browser test checks that `registerUIItem` and `provideModel` are absent

## 3. Docs

- [ ] 3.1 Document both calls on `lsg/Ref/Plugin-Host-API`
- [ ] 3.2 Update the plugins row of the Logseq-Desktop-in-Neovim audit
- [ ] 3.3 Add the journal entry file and the pull request's Changelog bullet

## 4. Try it

- [ ] 4.1 Build with `mise run build:release` and try a button with `mise run nvim:try --garden` on a copy of logseq-encode-garden
