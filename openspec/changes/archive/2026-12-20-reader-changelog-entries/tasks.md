## 1. Section check

- [x] 1.1 Add `scripts/release/changelog.py` with functions that parse a description's `## Changelog` section and check its bullets, with unit tests
- [x] 1.2 Add the `pr:changelog` task, and run its tests from `mise run test`
- [x] 1.3 Move the `title` job into `.github/workflows/pull-request-text.yml`, which runs on edits and also runs `pr:changelog`
- [x] 1.4 Add `.github/pull_request_template.md` with the section

## 2. Release entries

- [x] 2.1 Add the section rewrite to `scripts/release/changelog.py`, with unit tests for the fallback, `None`, ordering and the scenarios in the spec
- [x] 2.2 Add the `release:write-changelog` task, which reads the descriptions with `gh` and commits through the contents API
- [x] 2.3 Run the task in the Prepare release workflow before auto-merge is turned on
- [x] 2.4 Skip `release` commits in both release-plz configs

## 3. Preference and history

- [x] 3.1 Add a RuleSync rule on writing changelog entries and run `rulesync generate`
- [x] 3.2 Rewrite the recent releases' `CHANGELOG.md` sections in the new style
- [x] 3.3 After merge, rewrite the matching GitHub release notes with `gh release edit`
- [x] 3.4 Add the journal entry
