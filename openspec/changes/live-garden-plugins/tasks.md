## 1. Read the key

- [ ] 1.1 Add `garden_settings::read_live_plugins` that reads `:lsg/live-plugins` from `logseq/config.edn` and returns the checked manifest paths, with an error that names the key and the entry
- [ ] 1.2 Test the vector, a non-vector, a non-string entry, an absolute path, `..`, a symlink, a missing file and a garden without the key

## 2. Load the plugins in the live view

- [ ] 2.1 In `site::run`, set `SiteOptions::plugins` from the key, refuse a manifest with `build`, and fail the preparation with the reason when either check fails
- [ ] 2.2 Test that a live page lists the garden's plugin in `lsg-site.json` and serves its module, and that a bad entry fails the preparation with its reason
- [ ] 2.3 Add the How To's Clear-button plugin as a test fixture and test that clicking Clear empties the block in the buffer

## 3. Docs and try

- [ ] 3.1 Update lsg/How-To/Add-a-Site-Plugin: list the plugin in `:lsg/live-plugins`, drop the "doesn't load your own plugins yet" note, and say to review a garden's plugins before opening its live view
- [ ] 3.2 Add `:lsg/live-plugins` to lsg/Ref/Plugin-Host-API and the garden settings reference, and update the plugins row of the Logseq Desktop in Neovim audit
- [ ] 3.3 Try the Clear button with `mise run nvim:try --garden` on a copy of logseq-encode-garden
- [ ] 3.4 Write the journal entry file and the Changelog bullet
