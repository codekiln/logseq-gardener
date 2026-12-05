# Tasks

## 1. The key and the file checks

- [x] 1.1 Add `favicon.rs` to the SDK with the output names, the size limit and the checked `Favicons` value; unit-test each format check, the size limit and the path checks
- [x] 1.2 Read `:lsg/favicon` in `garden_settings.rs`, with errors for each malformed value; unit-test each error and the absent key

## 2. Files and links

- [x] 2.1 Make the publisher stop on a bad key, copy the files to the site root, reserve their names under `--readable-urls` and leave them out of `lsg-site.json`
- [x] 2.2 Add the links to the head of every full page and drop the installation `apple-touch-icon` link when the favicon key names one; add `tests/site_favicon.rs` covering every kind of page with and without readable URLs, fragments and redirects, the absent key, and both keys together
- [x] 2.3 Add a CLI test that a bad key exits 1 with empty stdout and no output

## 3. Help and documentation

- [x] 3.1 Add the favicons section to `lsg publish help` with a test, and run `mise run clilint:check`
- [x] 3.2 Add `lsg/Ref/Favicon Options` and link it from `lsg/Ref/Install Options`; run `mise run docs:check`

## 4. Verify

- [x] 4.1 Run `mise run ci` and `mise run openspec:validate`, then open the pull request with a cleanup sub-issue under Issue #965
