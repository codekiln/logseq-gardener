## 1. Release workflow

- [x] 1.1 Set `pr-run-mode = "skip"` in `dist-workspace.toml`, update its comment, and run `dist generate` to drop `pull_request` from `.github/workflows/release.yml`
- [x] 1.2 Update the comment in `.github/workflows/release-checks.yml` so it no longer describes a pull request run
- [x] 1.3 Run `mise run dist:check`

## 2. Benchmark paths

- [x] 2.1 Add the Neovim plugin, its tests and tasks, top-level Rust test files and agent tooling paths to the no-benchmark pattern in `.mise/tasks/pr/needs-benchmarks`, and update its comment and the CI comment that names the jobs
- [x] 2.2 Add cases to `mise run pr:needs-benchmarks-test` for each new path, a plugin-and-`crates/` change, and a `tests/fixtures/` change
- [x] 2.3 Run `mise run pr:needs-benchmarks-test`

## 3. Docs and checks

- [x] 3.1 Update the CI `changes` and Release rows in `logseq-gardener-docs/pages/lsg___Ref___Project-Checks.md`
- [x] 3.2 Add today's docs journal entry
- [ ] 3.3 Run `mise run openspec:validate` and `mise run ci`
