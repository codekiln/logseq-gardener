## Why

A green pull request often can't merge, because `main` requires each branch to be up to date and `main` moves faster than `ci` finishes. Each `feat` or `fix` merge starts a release pull request that merges a few minutes later, so `main` moves twice for every change, while `ci` takes about 25 minutes. Workers then merge `main` in again and wait for another run, or turn on auto-merge, which auto mode sometimes blocks. [PR #1583](https://github.com/codekiln/logseq-gardener/pull/1583) spent hours green and ready on 2026-12-28 for this reason. [Issue #1335](https://github.com/codekiln/logseq-gardener/issues/1335) asks for a design that lets ready pull requests merge without anyone updating them by hand.

## What Changes

- Recommend that codekiln turn off "Require branches to be up to date before merging" on `main` and keep `title` and `ci` as required checks. A pull request then merges as soon as its own checks pass and it has no conflict. The setting belongs to codekiln, so this change brings it to them as a decision and changes no setting itself.
- Add a `Main health` workflow that runs after each CI run on `main`. When `ci` fails on `main`'s newest commit, it opens one issue labelled `main-broken`, or comments on the open one. When `ci` passes again, it closes the issue. This catches the rare case where two pull requests pass on their own and break `main` together.
- Tell managers to give a `main-broken` issue a worker before any other work, in the standing priorities.
- Keep the journal handling from [PR #1336](https://github.com/codekiln/logseq-gardener/pull/1336) as it is: `merge=union` for the docs journals and the Journal conflicts workflow, which merges `main` into a pull request whose only conflict is a journal.
- Keep releases as they are: one release pull request after each `feat` or `fix` merge. Once branches no longer need to be up to date, a release pull request no longer holds anyone back.
- Update [lsg/Ref/Project-Checks](../../../logseq-gardener-docs/pages/lsg___Ref___Project-Checks.md) and the comments in the CI workflow to say how `main` is protected.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ci-workflow-runs`: adds a requirement that a failed `ci` run on `main` opens or updates one `main-broken` issue, and a passing run closes it.

## Impact

- New `.github/workflows/main-health.yml` and a `.mise/tasks/main/report-ci` task with its test.
- `.rulesync/rules/priorities.md` and the files RuleSync generates from it.
- `logseq-gardener-docs/pages/lsg___Ref___Project-Checks.md`, the comments in `.github/workflows/ci.yml`, and today's docs journal.
- No change to `lsg` itself.

## Citations

- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/AI/Rule/Escalate-Only-Decisions-at-My-Level](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Escalate-Only-Decisions-at-My-Level.md)
