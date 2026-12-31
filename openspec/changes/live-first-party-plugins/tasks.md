## 1. First-party steps on one page

- [ ] 1.1 Add `FirstPartyInputs::document`, a lookup of a prepared page's document by route, and make `ableton-set` read embedded pages through it
- [ ] 1.2 Add `FirstPartyStep::metadata`, the entries the step chose by page id, and fill it in every step
- [ ] 1.3 Unit test: each first-party step run on one page gives that page the same metadata and anchors as the step run on every page

## 2. Draw the edited page

- [ ] 2.1 In `render_edited`, answer `Plugins` only when the garden has a build plugin that is not first-party
- [ ] 2.2 Run each first-party step on the edited page with the lookup, and collect the page's metadata and anchors
- [ ] 2.3 Check each metadata entry against the limit with the page's visible plugin properties; over the limit answers `Plugins`
- [ ] 2.4 Draw the page with the step's anchors and put the new metadata in its head
- [ ] 2.5 Tests in `tests/one_page_render.rs`: a `maturity::` page, an episode page with a new chapter, a Set page, and a garden with a build plugin that is not first-party

## 3. Metadata in live updates

- [ ] 3.1 The live view remembers each page's `data-lsg-page` JSON and adds `page` to an update when it changed
- [ ] 3.2 `live.js` hands `page` to the live host module, which has the published host replace its page record before it calls plugins
- [ ] 3.3 Extend `mise run live:plugin-browser-test`: typing on a `maturity::` page redraws it and calls the plugin again, and a new chapter reaches the plugin's metadata

## 4. Docs and try

- [ ] 4.1 Update lsg/Ref/Plugin-Host-API and the plugins' row in the Logseq Desktop in Neovim audit
- [ ] 4.2 Try it with `mise run nvim:try --garden <copy>` on a copy of logseq-encode-garden
- [ ] 4.3 Journal entry file and Changelog bullet
