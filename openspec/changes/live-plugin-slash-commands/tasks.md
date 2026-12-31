## 1. Rank plugin labels in `lsg lsp`

- [ ] 1.1 Expose the SDK's command ranking as a public function, and test that it keeps registration order among equal matches
- [ ] 1.2 Read `plugins` from the `/_lsg/live/complete` body, defaulting to none, and pass it to `complete::items`
- [ ] 1.3 In a `/` context, append `{ label, plugin, from, to }` for each matching label after `lsg`'s own items; none in a `<` context or where no context starts
- [ ] 1.4 Test in `tests/lsp_live_view.rs`: a plugin label after the own commands, filtering by typed text, a label matching alone, and no items in a URL or a `<` context

## 2. Register and run commands in the browser

- [ ] 2.1 In the live `host.mjs`, add `command(state, label, callback)` that registers and returns a remover, and give `live.js` the labels and a runner through `window.logseqGardenerLiveHost`; clear the registry on `pagehide`
- [ ] 2.2 In the SDK `host.mjs`, add `registerSlashCommand` to the live host object only
- [ ] 2.3 In `live.js`, send the labels with each completion request, and on a pick remove the typed span, save, close, wait for the version, and run the callback with the block's element
- [ ] 2.4 Extend the live plugin browser test with a fixture plugin command: it joins the menu, filters, and its callback's `host.edit` lands; a throwing callback leaves the editor working; the published host lacks the member

## 3. Docs and release notes

- [ ] 3.1 Document `registerSlashCommand` in `lsg/Ref/Plugin-Host-API` and `lsg/How-To/Add-a-Site-Plugin`
- [ ] 3.2 Update the plugins row of the Logseq-Desktop-in-Neovim audit
- [ ] 3.3 Write the journal entry file and the pull request's Changelog bullet
- [ ] 3.4 Try it with `mise run nvim:try --garden` on a copy of logseq-encode-garden and a fixture plugin
