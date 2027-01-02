## 1. Fold edit

- [x] 1.1 Make `blocks::fold_all` leave a block without children open when it folds, with a Rust test

## 2. Host member

- [x] 2.1 Add `setBlockCollapsed` to the live host module through `extend`, built on `text` and `POST /_lsg/live/fold`, accepting a name or a `uuid` string and Logseq's four forms of `flag`
- [x] 2.2 Test it with a stubbed `fetch` in `tests/live-host.test.cjs`, and in `mise run live:plugin-browser-test` against the live server: a fold that lands, a toggle, a block without children and a stale read

## 3. Document and try

- [x] 3.1 Document the call in `lsg/Ref/Plugin-Host-API`, with how it maps to Logseq's
- [x] 3.2 Add `setBlockCollapsed` to the list of calls in `lsg/How-To/Add-a-Site-Plugin`, add the journal entry file, and write the Changelog bullet in the pull request
- [x] 3.3 Try the call in Chromium against `lsg lsp` with a page shaped like a journal: a parent with `id::` and a child, and a block without children
