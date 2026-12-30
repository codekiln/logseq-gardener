## Why

[Issue #998 · Cut the GitHub Actions minutes that pull requests and merges use](https://github.com/codekiln/logseq-gardener/issues/998) still has waste left after [PR #999](https://github.com/codekiln/logseq-gardener/pull/999). From December 23 to 29, 2026, the jobs API shows two kinds of runs that cannot catch anything new:

- The `Release` workflow ran dist's `plan` job on all 294 pull request pushes. The required `ci` job already runs `dist plan` and `dist generate --check` through `mise run ci`, so the plan job repeats it. Each of those runs also started a `Release retry` run, 276 in all.
- The benchmark jobs ran for pull requests that changed only the Neovim plugin, its tests or agent files. None of the benchmark jobs builds or reads those files, so their results could not change. Those runs used about 1,080 of the week's 5,490 benchmark minutes.

## What Changes

- dist no longer runs the `Release` workflow on a pull request (`pr-run-mode = "skip"`). Version tags build and publish as before, after the release checks.
- `mise run pr:needs-benchmarks` also prints `false` when every changed path is in the Neovim plugin (`lua/`, `plugin/`, `doc/`, `lazy.lua`, `build.lua`), in its tests (`tests/nvim/`, `tests/clipboard-stand-in/`, `.mise/tasks/nvim/`), a Rust integration test file at the top of `tests/`, or in agent and worktree tooling (`.claude/`, `.agents/`, `.paved/`, `.mise/tasks/work/`, `.mise/tasks/try/`).
- The spec names every benchmark job, including `lsp-replay`, which was added after the requirement was written.
- The Project Checks page describes both changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ci-workflow-runs`: a pull request runs no `Release` workflow, and the benchmark jobs skip pull requests that change only the Neovim plugin, its tests or agent tooling.

## Impact

- `dist-workspace.toml` and the generated `.github/workflows/release.yml`.
- `.github/workflows/release-checks.yml`: its comment no longer describes a pull request run.
- `.mise/tasks/pr/needs-benchmarks` and its test task.
- `logseq-gardener-docs/pages/lsg___Ref___Project-Checks.md`.
- The required checks, `title` and `ci`, are unchanged. Nothing changes on `main` or on a version tag.
