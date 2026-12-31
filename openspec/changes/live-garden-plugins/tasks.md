## 1. Read the key

- [x] 1.1 Add `garden_settings::read_live_plugins` that reads `:lsg/live-plugins` from `logseq/config.edn` and returns the checked manifest paths, with an error that names the key and the entry
- [x] 1.2 Test the vector, a non-vector, a non-string entry, an absolute path, `..`, a symlink, a missing file and a garden without the key

## 2. Load the plugins in the live view

- [x] 2.1 Add `SiteOptions::refuse_build_commands`, and in `site::run` set `SiteOptions::plugins` from the key with that switch on, failing the preparation with the reason when a check fails
- [x] 2.2 Test that the live page's host lists the garden's plugin and the view serves its module, and that a bad entry fails the preparation with its reason
- [x] 2.3 Add the How To's Clear-button plugin as a test fixture and test that clicking Clear empties the block in the buffer
- [x] 2.4 Test that `lsg publish` ignores the key

## 3. Docs and try

- [x] 3.1 Update lsg/How-To/Add-a-Site-Plugin: list the plugin in `:lsg/live-plugins`, drop the "doesn't load your own plugins yet" note, and say to review a garden's plugins before opening its live view
- [x] 3.2 Add `:lsg/live-plugins` to lsg/Ref/Plugin-Host-API and lsg/Ref/Publish-Options, and update the plugins row of the Logseq Desktop in Neovim audit
- [x] 3.3 Try the Clear button with `mise run nvim:try --garden` on a copy of logseq-encode-garden
- [x] 3.4 Write the journal entry file and the Changelog bullet
