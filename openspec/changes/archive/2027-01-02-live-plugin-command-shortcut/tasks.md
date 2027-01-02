## 1. Host

- [x] 1.1 Add `shortcut` to the live host module, `host.mjs`: Logseq's key from the binding, registration as a palette command that isn't listed, and nothing registered when no key is left
- [x] 1.2 Add `registerCommandShortcut` to the SDK's live host object next to `registerCommandPalette`, so a failed `setup` removes the plugin's shortcuts
- [x] 1.3 Unit-test the snake-case key, the string form and the refused keys in `tests/live-host.test.cjs`

## 2. Live view

- [x] 2.1 Leave unlisted plugin commands out of the palette's items in `live.js`, and keep running them from their keys
- [x] 2.2 Browser-test the scenarios in `.mise/tasks/live/palette-browser-test.py`, and check the published host leaves the member out in the plugins' browser test

## 3. Docs and try

- [x] 3.1 Document `registerCommandShortcut` in `lsg/Ref/Plugin-Host-API`, and update the plugins row of the Logseq-Desktop-in-Neovim audit
- [x] 3.2 Add the journal entry file and the PR's Changelog bullet
- [x] 3.3 Try it in Chromium on a live view of a garden, with the palette browser test
