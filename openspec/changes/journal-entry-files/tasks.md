## 1. Fold

- [x] 1.1 Add `.mise/tasks/docs/journal_entries.py` with the entry checks, the merge-order fold and the per-day block view
- [x] 1.2 Add the `docs:journal-fold` task and the `docs:journal-fold-test` task, and run the test from `mise run ci`
- [x] 1.3 Test two branches that each add an entry: both merge without conflict and fold in merge order

## 2. Checks

- [x] 2.1 Make `docs:check` fail on an entry the fold would refuse
- [x] 2.2 Check repeats across each day's journal and entries, and links of keys in entries

## 3. Workflows

- [x] 3.1 Fold before the Docs site build
- [x] 3.2 Add the daily Journal fold workflow that opens a self-merging pull request
- [x] 3.3 Note in the Journal conflicts workflow and `.gitattributes` that they stay only for pull requests opened before this change

## 4. Rule and docs

- [x] 4.1 Update "Log finished work in the docs journal" in `.rulesync/rules/goals.md` and run `rulesync generate`
- [x] 4.2 Update `lsg/Ref/Project-Checks` with the fold and the Journal fold workflow
- [x] 4.3 Log this change in an entry file
- [x] 4.4 Open a follow-up issue to remove the Journal conflicts workflow once no open pull request changes a journal: [Issue #2136](https://github.com/codekiln/logseq-gardener/issues/2136)
