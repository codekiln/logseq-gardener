## Decision

Each pull request writes its journal entry to a file of its own, `logseq-gardener-docs/.journal-entries/<YYYY_MM_DD>/<branch>.md`. `mise run docs:journal-fold` appends the entries to the end of their days' journals in the order they merged on `main`. The Docs site workflow folds before every build, so the published journal is the same as today, and a daily Journal fold pull request commits the fold to the graph. This removes the conflict instead of repairing it: no two pull requests change the same file.

## Context

`.rulesync/rules/goals.md` asks each pull request to add an entry to the day's journal in `logseq-gardener-docs/journals/`. When one merges, GitHub reports every other open pull request that added to the same journal as conflicting, because GitHub ignores the `merge=union` line in `.gitattributes`. The Journal conflicts workflow from [Issue #1335 · Let ready pull requests merge without falling behind main](https://github.com/codekiln/logseq-gardener/issues/1335) merges `main` into each one, and since [Issue #1944 · Journal merges cancel a pull request's long CI jobs](https://github.com/codekiln/logseq-gardener/issues/1944) it waits for the pull request's checks to finish first. Each round still costs a full CI run, about 15 minutes, and a pull request can lose the race to the next merge again and again. On 2026-12-30, PR #2092 went back to conflicting after several rounds, and thirteen how-to pull requests for Issue #1555 had to merge one at a time. Union merges also copied entries twice ([Issue #1706 · Journal entries repeat after union merges](https://github.com/codekiln/logseq-gardener/issues/1706)).

GitHub offers no merge queue to a repository a personal account owns, as the design for Issue #1335 found.

## Goals / Non-Goals

**Goals:**

- Two pull requests that each log their work never conflict over the journal.
- A reader of the published journal sees what they see today: one entry per change, at the end of the day's page, in the order the changes merged, as soon as the change merges.
- The graph in the repository stays a Logseq graph whose journals hold the entries, a day behind at most.

**Non-Goals:**

- Remove the Journal conflicts workflow now. The open pull requests that already add to a journal still need it; a follow-up issue removes it once none is left.
- Change what an entry says or who writes one.

## Decisions

### An entry file per pull request, folded later

The issue offered three options:

- **An entry file per pull request, folded into the journal later.** Chosen. Each pull request adds a file no other pull request touches, so neither Git nor GitHub sees a conflict. The entry stays in the diff, where review and `docs:check` see it, as the journal entry is today. Towncrier's news fragments and Changesets work the same way for changelogs.
- **The entry from the pull request description at merge time, as the changelog bullets are.** Also conflict-free, but the entry leaves the diff, so `docs:check` can't check its links and keys, and something still has to write it into the journal after the merge. The design for Issue #1335 noted it depends on a release after docs-only merges, and a docs-only merge may start no release.
- **Skip the full CI run when a merge of `main` touched only journals.** This keeps the conflict and makes each repair cheaper. A merge still has to happen, someone or something still pushes it, and a check that decides what to skip is a new place for a bug to hide a real failure.

### Where entry files live

`logseq-gardener-docs/.journal-entries/` sits beside the journals it feeds, and its leading dot hides it from the graph: Logseq skips hidden folders, `lsg` skips names that start with a dot ([lsg/Ref/Garden-Loading](../../../../logseq-gardener-docs/pages/lsg___Ref___Garden-Loading.md)), and `docs:check` already skips dotted paths when it looks for stray documents. Without the dot, every entry would load as a page of its own. The folder is named for the day in the journal file format, so the fold knows the journal without reading the entry, and the file is named for the branch, which is unique, so two pull requests never pick the same name.

### Fold order follows the merges

The fold orders a day's entries by the commit that added each file on the current branch, following first parents only. On `main` that is the squash or merge commit of each pull request, so the order is the order the pull requests merged, whatever the dates of their own commits. An entry not yet committed, such as the one in a pull request's preview build, comes last. Entries the journal already holds came from earlier merges, so appending keeps the whole day in merge order.

### Fold in the site build, and commit the fold once a day

Folding only at publish time would leave the repository's journals without the entries, so the graph opened in Logseq, the release archives and agents reading `journals/` would miss them. Folding on every push to `main` would open a pull request after every merge, each with a full CI run, the cost this change removes. A daily pull request costs one CI run a day. It touches only journals and entry files that have already merged, and other pull requests only add new entry files, so it conflicts with none of them. It uses the release app's token, as Prepare release does, so its checks run and auto-merge can merge it. While it waits, the next day's run rebuilds it from `main` with a force push.

The Docs site workflow folds in its own throwaway checkout before `docs:site`, so local `docs:site` runs and `docs:check` don't rewrite files in a contributor's working tree.

### Checks on entry files

`docs:check` fails on an entry the fold couldn't append: a file outside a folder named for a real day, a file that isn't Markdown, or one that doesn't start with a top-level block. Its repeat check now compares each day's journal and entries together, so an entry that copies a block already in the journal fails, as a union-merge copy does today. Entry files count as journal prose for the key-link check.

## Risks / Trade-offs

- [An agent with stale instructions appends to the journal] → It still works: the journal keeps `merge=union` and the Journal conflicts workflow still runs. `rulesync generate` gives every harness the new rule.
- [The daily fold pull request waits on a failing check] → Its checks fail only when `main` fails, which the Main health workflow already reports. Entries keep publishing from their files meanwhile.
- [The repository's journal files run up to a day behind] → The published site, the place readers read the journal, is never behind.
- [An entry's day folder differs from the day its pull request merged] → The author names the day, as they name the journal file today.

## Migration Plan

1. Merge this change. Pull requests opened afterwards write entry files.
2. Open pull requests that already append to a journal merge as before, with the Journal conflicts workflow.
3. When no open pull request changes a journal, a follow-up issue removes the Journal conflicts workflow, `pr:update-conflicting-branches` and `merge=union`.
4. To roll back, revert the change and run `mise run docs:journal-fold` once on `main`, so no entry is left in a file.

## Open Questions

None.
