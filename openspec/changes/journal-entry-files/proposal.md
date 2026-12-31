## Why

Every pull request adds its log entry to the same file, the day's docs journal, so each merge makes GitHub report every other open pull request that day as conflicting. GitHub ignores `merge=union`, so each of those pull requests needs `main` merged in and another CI run of about 15 minutes, and with several workers merging a ready pull request can lose that race for hours ([Issue #2133 · Stop the day's journal from making every open pull request conflict](https://github.com/codekiln/logseq-gardener/issues/2133)). The Journal conflicts workflow repairs each conflict after it happens; this change stops the conflict from happening.

## What Changes

- A pull request logs its work in a new file of its own, `logseq-gardener-docs/.journal-entries/<YYYY_MM_DD>/<branch>.md`, and leaves the day's journal alone. No two pull requests change the same file, so the journal makes no conflict.
- `mise run docs:journal-fold` appends each entry to the end of its day's journal, in the order the entries merged on `main`, and deletes the entry files.
- The Docs site workflow folds before it publishes, so the published journal shows each entry as soon as its pull request merges, as one block at the end of the day's page, as it does today.
- A new Journal fold workflow runs the fold on `main` once a day and opens a pull request with the result that merges itself when its checks pass, so the graph's own journal files catch up.
- `mise run docs:check` checks entry files: a folder named for a real day, a file that starts with a top-level block, no block that repeats one in its journal, and linked keys, as in journals.
- The rule in `.rulesync/rules/goals.md` and the Project checks reference page describe the new way. The Journal conflicts workflow and `merge=union` stay until no open pull request adds to a journal the old way.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `project-workflow`: adds the requirement that a pull request logs its work in an entry file of its own, and that a daily fold commits the entries to the journals.
- `docs-site`: adds the requirement that the published journal includes the entries not yet folded.

## Impact

- New: `.mise/tasks/docs/journal_entries.py`, the `docs:journal-fold` and `docs:journal-fold-test` tasks, `.github/workflows/journal-fold.yml`.
- Changed: `.mise/tasks/docs/docs.py`, `.mise/tasks/ci`, `.github/workflows/docs-site.yml`, `.rulesync/rules/goals.md` and its generated copies, `logseq-gardener-docs/pages/lsg___Ref___Project-Checks.md`, comments in `.gitattributes` and `.github/workflows/journal-conflicts.yml`.
- Contributors and agents write a new file instead of appending to the journal. A pull request opened before this change still works: it appends to the journal, and the Journal conflicts workflow still resolves its conflicts.
