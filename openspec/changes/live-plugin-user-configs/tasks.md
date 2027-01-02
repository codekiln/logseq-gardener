## 1. Settings

- [ ] 1.1 Read `:preferred-format` and `:start-of-week` into `GardenSettings`, with Logseq's defaults, and test them

## 2. Server

- [ ] 2.1 Add `GET /_lsg/live/configs`, which answers with the settings and the graph from `GardenSettings::read`

## 3. Browser

- [ ] 3.1 Add `getUserConfigs` and `getCurrentGraph` to the live host module and to the site host's live calls, each on its own line in its alphabetical place

## 4. Checks

- [ ] 4.1 In `tests/lsp_live_view.rs`: the route's answer for a garden with settings and for one without `logseq/config.edn`, and the refusal without a token
- [ ] 4.2 In `tests/live-host-user-configs.test.cjs`: the calls' answers, the theme and language from the browser, and `null` when the route fails

## 5. Docs

- [ ] 5.1 Document both calls on `lsg/Ref/Plugin-Host-API`, with each value's source
- [ ] 5.2 Add the journal entry file and the pull request's Changelog bullet
