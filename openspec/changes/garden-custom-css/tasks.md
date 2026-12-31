## 1. SDK

- [x] 1.1 Add `SiteOptions::garden_stylesheet`, read `<root>/logseq/custom.css` with the stylesheet rules checked inside the garden, and link it as `custom.css?v=<digest>`
- [x] 1.2 Set `garden_stylesheet` in `local_options()`
- [x] 1.3 Test: the link and the served file, no link for a missing or empty file, `--stylesheet` wins, publish ignores the file, a linked file fails

## 2. Live view

- [x] 2.1 Track the stylesheet link each page was sent and add `styles` to an update when it changed
- [x] 2.2 In `live.js`, set, add or remove the `custom.css` link on `styles`
- [x] 2.3 Test the update carries `styles` after the file changes

## 3. Docs and try

- [x] 3.1 Update the live view How To, the preview How To and the audit row for custom CSS
- [x] 3.2 Try both views with `mise run nvim:try --garden <copy>` on a copy of logseq-encode-garden
- [x] 3.3 Changelog bullet and journal entry file
