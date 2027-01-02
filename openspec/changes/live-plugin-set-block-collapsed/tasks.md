## 1. Fold edit

- [ ] 1.1 Make `blocks::fold_all` leave a block without children open when it folds, with a Rust test

## 2. Host member

- [ ] 2.1 Add `setBlockCollapsed` to the live host module through `extend`, built on `text` and `POST /_lsg/live/fold`, accepting a name or a `uuid` string and Logseq's four forms of `flag`
- [ ] 2.2 Test it with a stubbed `fetch` in `tests/live-host.test.cjs`, and in `mise run live:plugin-browser-test` against the live server: a fold that lands, a toggle, a block without children and a stale read

## 3. Document and try

- [ ] 3.1 Document the call in `lsg/Ref/Plugin-Host-API`, with how it maps to Logseq's
- [ ] 3.2 Update the Logseq-Desktop-in-Neovim audit row for plugins, add the journal entry file, and write the Changelog bullet in the pull request
- [ ] 3.3 Try the call with `mise run nvim:try --garden` on a copy of logseq-encode-garden
