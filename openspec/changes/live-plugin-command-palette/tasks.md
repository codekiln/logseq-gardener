## 1. Host

- [ ] 1.1 Add the plugins' palette commands to the live host module, `host.mjs`: registration with the key checks, a remover, clearing on page leave, and the names passed to the callback
- [ ] 1.2 Add `registerCommandPalette` to the SDK's live host object next to `registerSlashCommand`, so a failed `setup` removes the plugin's commands
- [ ] 1.3 Unit-test the key form and the key checks in `tests/live-host.test.cjs`

## 2. Live view

- [ ] 2.1 Keep the view's own keys on `window.logseqGardenerLive` for the host's key check
- [ ] 2.2 Merge the plugins' commands into the palette's list, with `where` from the mode, and run them from the editor, the selection and the page
- [ ] 2.3 Run a plugin command from its key with a capture-phase listener
- [ ] 2.4 Browser-test the scenarios in `.mise/tasks/live/palette-browser-test.py`, and check the published host leaves the member out in the plugins' browser test

## 3. Docs and try

- [ ] 3.1 Document `registerCommandPalette` in `lsg/Ref/Plugin-Host-API`, mention it in the live view's How To, and update the plugins row of the Logseq-Desktop-in-Neovim audit
- [ ] 3.2 Add the journal entry file and the PR's Changelog bullet
- [ ] 3.3 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden
