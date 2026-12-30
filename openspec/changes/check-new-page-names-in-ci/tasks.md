## 1. Task

- [x] 1.1 Port `logseq:check-page-names` to `.mise/tasks/logseq/check-page-names`, with `#MISE description` and `#USAGE` metadata and nothing personal in it
- [x] 1.2 Add `scripts/check-page-names/test_check_page_names.py` covering staged additions, a merge, `--base`, edits, files outside a garden, suggestions and `--report`, and run it from `mise run test`

## 2. Action

- [x] 2.1 Add `.github/actions/check-page-names/action.yml` with `base` and `working-directory` inputs, base resolution, shallow-clone deepening and the skip notice
- [x] 2.2 Add a fixture garden under `tests/fixtures/check-page-names/` and a `page-names` job in `.github/workflows/ci.yml` that runs the action on the pull request and on the fixture, expecting a pass and a failure

## 3. Documentation

- [x] 3.1 Add `lsg/How-To/Check-New-Page-Names-in-CI` with the workflow step, pinned to a release tag, and the local hook setup
- [x] 3.2 Add the docs journal entry for Issue #1943
