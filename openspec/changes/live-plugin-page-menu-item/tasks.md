## 1. Host

- [ ] 1.1 Add `pageMenuItem(state, label, callback)` to the live module `host.mjs`, with its own list cleared on `pagehide`, and `pageMenuItems()` and `runPageMenuItem(index, label, page)` on `window.logseqGardenerLiveHost`
- [ ] 1.2 Add `registerPageMenuItem` to the SDK's live host object, with its remover in `state.commands` so a failed `setup` drops it
- [ ] 1.3 Draw the plugins' items after Make public in `live.js`'s `pageMenu()` each time More opens, shown when the page items show, and run the chosen one with the page's title in lower case

## 2. Tests

- [ ] 2.1 Unit tests in `tests/live-host.test.cjs`: registration, a refused label or callback, removal, a stale index or label that runs nothing, and a rejected callback logged under the plugin's id
- [ ] 2.2 Browser test in `live:plugin-browser-test`: the item follows Make public, choosing it closes More and runs the callback with `{ page: 'fruit' }` that reads the page and sets a property, a zoomed view leaves it out, a throwing callback is logged and More keeps working, a removed item and a failed plugin's item stay out
- [ ] 2.3 The published-site browser test checks that `registerPageMenuItem` is absent

## 3. Docs

- [ ] 3.1 Document the member in `lsg/Ref/Plugin-Host-API`
- [ ] 3.2 Mention it in `lsg/How-To/Add-a-Site-Plugin` and the More section of `lsg/How-To/See-a-Page-Live-in-a-Browser`
- [ ] 3.3 Update the plugins row of the Logseq-Desktop-in-Neovim audit
- [ ] 3.4 Write the journal entry file and the pull request's Changelog bullet

## 4. Try it

- [ ] 4.1 Build with `mise run build:release` and try the item with `mise run nvim:try --garden` on a copy of logseq-encode-garden
