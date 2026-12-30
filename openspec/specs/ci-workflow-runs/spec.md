# ci-workflow-runs Specification

## Purpose

Spend GitHub Actions minutes where they matter: a pull request builds and tests lsg on Linux, release archives build on version tags, benchmarks run only for changes to code or benchmark inputs, and a failed run on `main` is reported as an issue a manager finds.

## Requirements

### Requirement: Build release archives on version tags only

`dist-workspace.toml` SHALL set `pr-run-mode = "skip"`, so the `Release` workflow does not run on a pull request. The required `ci` job SHALL keep checking the dist configuration on each pull request with `dist generate --check` and `dist plan`, through `mise run ci`. On a version tag, the `Release` workflow SHALL run the release checks in `release-checks.yml` alongside the builds of every target in `dist-workspace.toml`, and SHALL create the GitHub Release only when the checks and every build pass. `dist-workspace.toml` SHALL list `release-checks.yml` under `local-artifacts-jobs`, so that every file dist generates stays under `dist generate --check`.

#### Scenario: Pull request

- **WHEN** a pull request is opened or updated
- **THEN** no `Release` run starts, and the `ci` job runs `dist generate --check` and `dist plan`

#### Scenario: Pull request breaks the dist configuration

- **WHEN** a pull request changes `dist-workspace.toml` so that `.github/workflows/release.yml` no longer matches it, or so that `dist plan` fails
- **THEN** the `ci` job fails

#### Scenario: Version tag

- **WHEN** `Prepare release` pushes a `v<version>` tag
- **THEN** the `Release` run runs `mise run ci` in its release checks, builds every target in `dist-workspace.toml` and publishes the GitHub Release

#### Scenario: Release check fails on a version tag

- **WHEN** the release checks fail in the `Release` run for a `v<version>` tag
- **THEN** the `host` job is skipped, and the tag has no GitHub Release

### Requirement: Run the benchmark jobs only for pull requests that change code or benchmark inputs

CI's `build-plugins`, `publication-speed`, `offline-browser` and `lsp-replay` jobs SHALL run only on a pull request for which `mise run pr:needs-benchmarks` prints `true`. The task SHALL print `false` for a release-plz head branch, and for a pull request whose every changed path is one of these:

- under `openspec/`, `logseq-gardener-docs/`, `.rulesync/`, `.claude/`, `.agents/`, `.paved/`, `experiments/` or `licenses/`;
- the Neovim plugin: under `lua/`, `plugin/` or `doc/`, or `lazy.lua` or `build.lua`;
- the Neovim plugin's tests and tasks: under `tests/nvim/`, `tests/clipboard-stand-in/`, `.mise/tasks/nvim/`, `.mise/tasks/work/` or `.mise/tasks/try/`;
- a Rust integration test file directly in `tests/`, such as `tests/lsp_completion.rs`;
- a Markdown file at the repository root, `LICENSE`, `THIRD_PARTY_LICENSES.txt` or `lefthook.yml`.

It SHALL print `true` for any other change, including a file under `tests/fixtures/` or `tests/page-search/`, which the benchmarks or lsg read. These jobs SHALL not run on a push to `main`.

#### Scenario: Code change

- **WHEN** a pull request changes `src/main.rs` and an OpenSpec task list
- **THEN** the benchmark jobs run

#### Scenario: OpenSpec-only change

- **WHEN** a pull request changes only files under `openspec/`
- **THEN** the benchmark jobs are skipped, and `title` and `ci` run

#### Scenario: Neovim plugin change

- **WHEN** a pull request changes only `lua/lsg/init.lua`, `tests/nvim/lsg_spec.lua` and `doc/lsg.txt`
- **THEN** the benchmark jobs are skipped

#### Scenario: Neovim plugin and language server change

- **WHEN** a pull request changes `lua/lsg/init.lua` and a file under `crates/`
- **THEN** the benchmark jobs run

#### Scenario: Benchmark fixture change

- **WHEN** a pull request changes only a file under `tests/fixtures/`
- **THEN** the benchmark jobs run

#### Scenario: Release pull request

- **WHEN** release-plz opens a pull request from a `release-plz-` branch
- **THEN** the benchmark jobs are skipped

#### Scenario: Merge to main

- **WHEN** a pull request merges into `main`
- **THEN** CI runs `ci` and none of the benchmark jobs

### Requirement: Cancel a pull request's older run when a newer push arrives

The CI and Docs site workflows SHALL cancel a pull request's running or queued run when a newer push to that pull request starts a run. A run for a push to `main` or a manual run SHALL not cancel or be cancelled by another run.

#### Scenario: Two pushes to one pull request

- **WHEN** a contributor pushes twice to a pull request within a minute
- **THEN** the CI and Docs site runs for the first push are cancelled and the runs for the second finish

#### Scenario: Two merges to main

- **WHEN** two pull requests merge into `main` a minute apart
- **THEN** CI and Docs site finish a run for each merge commit

### Requirement: Build lsg on macOS and Windows each Monday and on demand

A `Platform builds` workflow SHALL build `lsg` with `cargo build --release --locked` each Monday and when started by hand, on the runners the `Release` workflow uses: `aarch64-apple-darwin` cross-compiled on `macos-15-intel`, and `x86_64-pc-windows-msvc` on `windows-2022`. The workflow SHALL check that the Apple silicon binary is arm64 and signed, and SHALL keep the binary as a workflow artifact.

#### Scenario: Scheduled run

- **WHEN** Monday 06:17 UTC arrives
- **THEN** the workflow builds `lsg` for both targets and fails when either build fails

#### Scenario: Apple silicon binary is the wrong architecture or unsigned

- **WHEN** the cross-compiled Apple silicon binary is not arm64, or `codesign --verify` rejects it
- **THEN** the Apple silicon build fails

### Requirement: Report a failed ci run on main as one issue

The `Main health` workflow SHALL run each time the CI workflow completes for a push to `main`, and SHALL act only when the run's commit is still `main`'s newest commit. When that run failed, the workflow SHALL open an issue labelled `main-broken` that links the run and the commit, or SHALL comment with those links on the open `main-broken` issue when one exists. When that run succeeded, the workflow SHALL close the open `main-broken` issue with a comment that links the run. A cancelled or skipped run SHALL change no issue.

#### Scenario: First failure on main

- **WHEN** CI fails for `main`'s newest commit and no `main-broken` issue is open
- **THEN** `Main health` opens one issue labelled `main-broken` that links the failed run and the commit

#### Scenario: Another failure while the issue is open

- **WHEN** CI fails for `main`'s newest commit and a `main-broken` issue is open
- **THEN** `Main health` comments on that issue with links to the failed run and the commit, and opens no other issue

#### Scenario: Main passes again

- **WHEN** CI passes for `main`'s newest commit and a `main-broken` issue is open
- **THEN** `Main health` closes the issue with a comment that links the passing run

#### Scenario: A run for an older commit finishes late

- **WHEN** CI fails or passes for a commit that is no longer `main`'s newest commit
- **THEN** `Main health` opens, comments on and closes no issue

#### Scenario: Cancelled run

- **WHEN** a CI run for `main`'s newest commit is cancelled
- **THEN** `Main health` opens, comments on and closes no issue
