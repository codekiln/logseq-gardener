## Decision

Turn off "Require branches to be up to date before merging" on `main`, keep `title` and `ci` as required checks, and add a `Main health` workflow that reports a failed `ci` run on `main` as one issue. A pull request then merges as soon as its own checks pass and GitHub reports no conflict. The branch protection setting is codekiln's to change, so the worker brings it to them on a decision page with the exact setting; everything else in this change lives in the repository.

## Context

Branch protection on `main` today:

- required checks `title` and `ci`, with `strict: true`, the API name for "Require branches to be up to date before merging";
- no required reviews, no required linear history, and `enforce_admins` off.

`ci` takes about 25 minutes. Each `feat` or `fix` merge starts `Prepare release`, which opens a release pull request and turns on its auto-merge; the release pull request merges once its own `ci` passes. So `main` moves twice for each change. On 2026-12-28, `main` moved a dozen times between 10:00 and 16:00 UTC, about every half hour, so a branch that started `ci` right after a merge was often behind again when `ci` finished.

[PR #1336](https://github.com/codekiln/logseq-gardener/pull/1336) already handled the journals. Most pull requests add a block to the day's docs journal. `.gitattributes` marks the journals `merge=union`, and the Journal conflicts workflow merges `main` into each pull request that GitHub reports as conflicting when Git merges it cleanly. PR #1336 also added `merge_group` triggers to CI and Pull request text, so a merge queue could run the required checks.

## Goals / Non-Goals

**Goals:**

- A pull request whose own `title` and `ci` checks pass, with no conflict, merges without anyone merging `main` into it first.
- A break in `main` that no single pull request caused is reported where a manager finds it, and is fixed before new work starts.

**Non-Goals:**

- Make `ci` faster, by caching or by running only the parts a change affects. It would shorten every wait, but it doesn't stop a branch falling behind while `main` moves, so it is a separate issue.
- Write the docs journal from the pull request description at release time, so pull requests never touch a journal file. See the journal decision below for when to take this up.

## Decisions

### Drop the up-to-date requirement, rather than use a merge queue

A GitHub merge queue would be the standard answer: it tests each pull request on top of `main` and the pull requests ahead of it, then merges. GitHub offers merge queues only for repositories that an organization owns, and a personal account owns this one. Moving the repository to an organization would change its URL, the docs site at `codekiln.github.io/logseq-gardener`, and the `mise use github:codekiln/logseq-gardener` install line, so it is a much larger decision than the problem calls for. The `merge_group` triggers from PR #1336 stay, so a queue works the day the repository moves.

Without a queue, the up-to-date requirement is the only thing that tests a pull request on top of the newest `main` before it merges. Dropping it means two pull requests can each pass on their own and fail together. In this repository that risk is small and already partly covered:

- Most pull requests touch separate files: a lesson, a feature, an OpenSpec change.
- GitHub still blocks a pull request with a real conflict.
- Each release pull request is cut from the newest `main` and must pass `ci` before it merges and tags a release, so a broken `main` doesn't ship.
- CI already runs on every push to `main`. The new `Main health` workflow turns a failure there into an issue, and the standing priorities give that issue a worker first.

This follows [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md): "Require branches to be up to date" is off by default in GitHub, and most projects without a merge queue leave it off.

Alternatives considered:

- **Keep the requirement and rely on auto-merge with a bot that merges `main` in.** Each update starts a new 25-minute run, and the bot races every other merge. That is the situation today.
- **Batch release pull requests, such as one release a day.** `main` would move about half as often, but a branch would still fall behind each time another pull request merged, and codekiln asked for merged work to be released quickly so they can give feedback on it.

### Keep one release pull request per change

With the up-to-date requirement gone, a release pull request merging no longer holds any other pull request back, so batching releases would only delay feedback. `Prepare release` and release-plz stay as they are.

### Keep the journal handling from PR #1336 for now

GitHub ignores `merge=union` when it decides whether a pull request conflicts, so after a pull request adds to today's journal, every other open pull request that adds to the same journal shows a conflict. The Journal conflicts workflow merges `main` into each one and pushes, and CI runs again. That costs one extra run for each such pull request, but no one has to act, and once branches no longer need to be up to date, a release pull request never causes it, because release pull requests don't touch the journals.

The larger fix is to stop pull requests writing to a shared journal file at all, such as a `## Journal` section in the pull request description that the release pull request writes into the journal for the day the pull request merged. It changes how every contributor logs work and depends on a release happening after docs-only merges, so it waits until the extra runs show up as a real delay after this change. If they do, open an issue for it that links this design.

### Report a broken `main` as one issue

`Main health` runs on `workflow_run` when CI completes for a push to `main`. It looks only at runs for `main`'s newest commit, so a slow run for an older commit can't reopen or close the issue after a newer commit has been tested. A failure opens an issue labelled `main-broken` with links to the run and the commit, or comments on the one already open; a pass closes it. A cancelled or skipped run changes nothing. The logic lives in a mise file task, `main:report-ci`, so it can be tested without GitHub, as the other CI tasks are.

The issue is the signal because managers already read issues and the standing priorities already order work by them. A failure email reaches only the person who merged.

## Risks / Trade-offs

- [Two pull requests that pass on their own break `main` together] → CI on `main` catches it within one run, `Main health` opens the `main-broken` issue, the next release pull request fails `ci` and does not release, and a manager gives the issue a worker before new work.
- [A `main-broken` issue stays open after someone fixes `main` by hand] → The next passing CI run on `main` closes it.
- [codekiln keeps the up-to-date requirement] → `Main health` and the priority still help, and the problem stays as it is today.

## Migration Plan

1. Merge this change: `Main health`, `main:report-ci`, the priority and the docs.
2. codekiln turns off "Require branches to be up to date before merging" on `main`, from the decision page or with `gh api --method PATCH repos/codekiln/logseq-gardener/branches/main/protection/required_status_checks -F strict=false`.
3. To roll back, codekiln sets `strict=true` again. `Main health` can stay either way.

## Open Questions

None. The one setting that is codekiln's to change is on the decision page.
