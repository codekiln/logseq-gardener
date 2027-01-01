## 1. Property text

- [x] 1.1 Add functions to `host.mjs` that read, set and remove one property in a block's text, placing a new one after the other properties and before `collapsed::`, with Node tests in `tests/live-host.test.cjs` for each scenario of the spec

## 2. Host members

- [x] 2.1 Add `getBlockProperty`, `upsertBlockProperty` and `removeBlockProperty` to the live host module, built on `text` and `edit`, accepting a name or a `uuid` string, and pass them through the site host; leave them out of the published host
- [x] 2.2 Test the members with a stubbed `fetch`, and in `mise run live:plugin-browser-test` against the live server: a set that lands, a stale read, a value with a line break, and a removal

## 3. Document and try

- [x] 3.1 Document the three calls in `lsg/Ref/Plugin-Host-API`, with how each maps to Logseq's
- [x] 3.2 Update the Logseq-Desktop-in-Neovim audit row for plugins, add the journal entry file, and write the Changelog bullet in the pull request
- [x] 3.3 Try the calls with `mise run nvim:try --garden` on a copy of logseq-encode-garden
