## 1. Notices

- [ ] 1.1 Draw the notice stack in `live.js` and `live.css`: status icon, text, close button, Clear all, roles, timeouts and keys; expose `showMsg` and `closeMsg` on `window.logseqGardenerLive`
- [ ] 1.2 Show `report(null, …)` results as six-second warning notices, and "Template already exists!" as an error notice with the form left open

## 2. Host

- [ ] 2.1 Rename the host module's `settingsOn` to `extend` and add `showMsg` and `closeMsg` there; call `extend` from the SDK's host

## 3. Tests

- [ ] 3.1 Unit tests for the notice stack in `tests/live-view.test.cjs` and for the host members in `tests/live-host.test.cjs`
- [ ] 3.2 Browser test in `live:plugin-browser-test`: a success notice closes after 2 seconds, an error stays and closes on click, a keyed notice is replaced and closed, content is text
- [ ] 3.3 Update the block menu browser test for the template notice, and check that the published host has no `showMsg`

## 4. Docs

- [ ] 4.1 Document the calls in `lsg/Ref/Plugin-Host-API` and mention them in `lsg/How-To/Add-a-Site-Plugin`
- [ ] 4.2 Update the plugins row of the Logseq-Desktop-in-Neovim audit
- [ ] 4.3 Write the journal entry file and the pull request's Changelog bullet

## 5. Try it

- [ ] 5.1 Build with `mise run build:release` and try a message from a plugin with `mise run nvim:try --garden` on a copy of logseq-encode-garden
