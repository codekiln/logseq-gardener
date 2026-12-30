## 1. Tag step

- [x] 1.1 Add `release:tag-missing`, which tags the commit that set the version in `Cargo.toml` when the remote has no tag for it
- [x] 1.2 Run it from `release:publish` after `release-plz release`, pushing with `GIT_TOKEN` in CI

## 2. Tests and docs

- [x] 2.1 Add `release:tag-missing-test` on a throwaway repository and run it from `mise run ci`
- [x] 2.2 Say in `lsg/Releases` that each run tags a version that has no tag
- [x] 2.3 Add a journal entry for today
