## 1. Report a broken main

- [x] 1.1 Add `.mise/tasks/main/report-ci`, which takes the run's commit, conclusion and URL, compares the commit with `main`'s newest commit, and opens, comments on or closes the `main-broken` issue
- [x] 1.2 Add `.mise/tasks/main/report-ci-test`, which runs the task against a stub `gh` for each scenario in the spec, and run it from `mise run ci`
- [x] 1.3 Add `.github/workflows/main-health.yml`, which runs `main:report-ci` on `workflow_run` when CI completes for a push to `main`, with `issues: write`

## 2. Rules and docs

- [x] 2.1 Add "Fix a broken main first" to `.rulesync/rules/priorities.md` and run `rulesync generate`
- [x] 2.2 Update `lsg/Ref/Project-Checks` and the comments in `.github/workflows/ci.yml` to say how `main` is protected and what `Main health` does
- [x] 2.3 Add today's docs journal entry

## 3. Branch protection

- [ ] 3.1 Bring codekiln a decision page to turn off "Require branches to be up to date before merging" on `main`, with the exact command, and tell the manager which pane waits
