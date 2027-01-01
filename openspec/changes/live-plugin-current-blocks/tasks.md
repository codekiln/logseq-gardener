## 1. Host

- [ ] 1.1 In live.js, set `state.focus()` to return the editor's block element, the zoomed block element and the selected block elements still on the page, in page order
- [ ] 1.2 In the live `host.mjs`, add `currentPage`, `currentBlock` and `selectedBlocks`, and spread them onto the host in the site's `host.mjs`
- [ ] 1.3 Unit tests in `tests/live-host.test.cjs` for each call's answers, the fallback to the first selected block and the `null` answers
- [ ] 1.4 A plugin browser test that selects two blocks and reads them, edits a block and reads it, and zooms and reads the page

## 2. Docs and try

- [ ] 2.1 Document the calls on `lsg/Ref/Plugin-Host-API` and update the audit row for plugin APIs
- [ ] 2.2 Try a plugin that uses the calls with `mise run nvim:try --garden` on a copy of logseq-encode-garden
- [ ] 2.3 Journal entry file and the pull request's Changelog bullet
