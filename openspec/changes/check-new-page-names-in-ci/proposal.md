## Why

A Logseq page whose file name has a space or a `%` escape gets a page name, a file name and a published address that don't match. codekiln's gardens catch such a page only in a pre-commit hook, so a rebase, a commit made with `--no-verify` or a merge on GitHub can still land one. The hook's code sits in codekiln's private dotfiles, which a public garden's CI can't read. On 2026-12-29 codekiln decided that the check moves to logseq-gardener as a reusable GitHub Action that every repository with a Logseq graph can call ([lefthook/Decision/Run-Page-Names-and-Identity-Guard-in-CI](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/lefthook___Decision___Run-Page-Names-and-Identity-Guard-in-CI.md), [Issue #1943](https://github.com/codekiln/logseq-gardener/issues/1943)).

## What Changes

- Add the mise task `logseq:check-page-names`, ported from the dotfiles' global task of the same name, with its `--base` and `--report` options.
- Add the composite action `.github/actions/check-page-names`, which runs that task over the pages a pull request adds. It needs no token, no mise and no Rust build.
- Run the action in this repository's CI on its own pull requests and on a fixture graph that adds a badly named page.
- Add a How To page that shows a garden how to call the action, pinned to a release tag.

## Capabilities

### New Capabilities

- `page-name-check`: which new page files fail the page-name rule, and how a repository runs the check locally and in CI.

### Modified Capabilities

None.

## Impact

- New files: `.mise/tasks/logseq/check-page-names`, `.github/actions/check-page-names/action.yml`, a test under `scripts/check-page-names/`, a fixture graph under `tests/fixtures/`, and a How To page in `logseq-gardener-docs/pages/`.
- `.github/workflows/ci.yml` gains a job that runs the action. `mise run test` runs the new tests.
- Follow-ups in other repositories, after a release carries the action: the dotfiles' global task becomes a wrapper around this task, and each garden's CI adds the action as a step.
