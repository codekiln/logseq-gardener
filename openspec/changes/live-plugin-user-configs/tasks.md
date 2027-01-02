## 1. Settings

- [x] 1.1 Read `:preferred-format` and `:start-of-week` into `GardenSettings`, with Logseq's defaults, and test them

## 2. Server

- [x] 2.1 Add `GET /_lsg/live/configs`, which answers with the settings and the graph from `GardenSettings::read`

## 3. Browser

- [x] 3.1 Add `getUserConfigs` and `getCurrentGraph` through the live host module's `extend`, each on its own line in its alphabetical place, so the published site's host stays within its size budget

## 4. Checks

- [x] 4.1 In `tests/lsp_live_view.rs`: the route's answer for a garden with settings and for one without `logseq/config.edn`, and the refusal without a token
- [x] 4.2 In `tests/live-host-user-configs.test.cjs`: the calls' answers, the theme and language from the browser, and `null` when the route fails

## 5. Docs

- [x] 5.1 Document both calls on `lsg/Ref/Plugin-Host-API`, with each value's source
- [x] 5.2 Add the journal entry file and the pull request's Changelog bullet
