## 1. Paved path

- [x] 1.1 Add `--profile-only` to `.mise/tasks/nvim/lazyvim-check`
- [x] 1.2 Add `.mise/tasks/nvim/try`, and list `.try/` in `.gitignore`
- [x] 1.3 Run `mise run nvim:try --lua` on the docs graph and on a shared clone of logseq-encode-garden, and record that no permission prompt appeared

## 2. Config layer and diagnostic

- [x] 2.1 Add `.paved/build-and-try/README.md`, `guards.md` and `lessons.md`, with the #1352 incident as the first lesson
- [x] 2.2 Add `.mise/tasks/try/doctor`, and check its exit status with and without a build

## 3. Instructions and records

- [x] 3.1 Name the paved path in `.rulesync/rules/overview.md`, the parity loop's try step in `.rulesync/rules/priorities.md`, and `CONTRIBUTING.md`, then run `rulesync generate`
- [x] 3.2 Add a docs journal entry and a log-agent-improvement page that links this pull request and dotfiles PR #986
