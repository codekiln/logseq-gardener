## 1. Host

- [ ] 1.1 Add `menuItem(state, label, callback)` to the live module `host.mjs`, with its own list cleared on `pagehide`, and `menuItems()` and `runMenuItem(index, label, element)` on `window.logseqGardenerLiveHost`
- [ ] 1.2 Add `registerBlockContextMenuItem` to the SDK's live host object, with its remover in `state.commands` so a failed `setup` drops it
- [ ] 1.3 Append the plugins' items after Collapse all in `live.js`'s block menu, and leave the selection menu as it is

## 2. Tests

- [ ] 2.1 Unit tests in `tests/live-host.test.cjs`: registration, a refused label or callback, removal, and a stale index or label that runs nothing
- [ ] 2.2 Browser test in `live:plugin-browser-test`: the item follows Collapse all, choosing it sets a property on the right-clicked block, the selection menu leaves it out, a throwing callback is logged and the menu keeps working, a removed item and a failed plugin's item stay out
- [ ] 2.3 The published-site browser test checks that `registerBlockContextMenuItem` is absent

## 3. Docs

- [ ] 3.1 Document the member in `lsg/Ref/Plugin-Host-API`, with the difference from Logseq's `uuid`
- [ ] 3.2 Mention it in `lsg/How-To/Add-a-Site-Plugin` and the block menu section of `lsg/How-To/See-a-Page-Live-in-a-Browser`
- [ ] 3.3 Update the plugins row of the Logseq-Desktop-in-Neovim audit
- [ ] 3.4 Write the journal entry file and the pull request's Changelog bullet

## 4. Try it

- [ ] 4.1 Build with `mise run build:release` and try the item with `mise run nvim:try --garden` on a copy of logseq-encode-garden
