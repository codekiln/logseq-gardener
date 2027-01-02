## 1. Host

- [ ] 1.1 Add `shortcut` to the live host module, `host.mjs`: Logseq's key from the binding, registration as a palette command that isn't listed, and nothing registered when no key is left
- [ ] 1.2 Add `registerCommandShortcut` to the SDK's live host object next to `registerCommandPalette`, so a failed `setup` removes the plugin's shortcuts
- [ ] 1.3 Unit-test the snake-case key, the string form and the refused keys in `tests/live-host.test.cjs`

## 2. Live view

- [ ] 2.1 Leave unlisted plugin commands out of the palette's items in `live.js`, and keep running them from their keys
- [ ] 2.2 Browser-test the scenarios in `.mise/tasks/live/palette-browser-test.py`, and check the published host leaves the member out in the plugins' browser test

## 3. Docs and try

- [ ] 3.1 Document `registerCommandShortcut` in `lsg/Ref/Plugin-Host-API`, and update the plugins row of the Logseq-Desktop-in-Neovim audit
- [ ] 3.2 Add the journal entry file and the PR's Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
