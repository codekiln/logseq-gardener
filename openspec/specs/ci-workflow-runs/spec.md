# ci-workflow-runs Specification

## Purpose

Spend GitHub Actions minutes where they matter: a pull request builds and tests lsg on Linux, release archives build on version tags, benchmarks run only for changes to code or benchmark inputs, and a failed run on `main` is reported as an issue a manager finds.

## Requirements

### Requirement: Build release archives on version tags only

`dist-workspace.toml` SHALL set `pr-run-mode = "plan"`, so the `Release` workflow on a pull request runs dist's `plan` job and builds no archive. The release checks in `release-checks.yml` SHALL run on a version tag and SHALL be skipped on a pull request. On a version tag, the `Release` workflow SHALL run the release checks and then build every target in `dist-workspace.toml`.

#### Scenario: Pull request

- **WHEN** a pull request is opened or updated
- **THEN** the `Release` run completes its `plan` job and runs no macOS, Windows or Linux build job and no release checks

#### Scenario: Version tag

- **WHEN** `Prepare release` pushes a `v<version>` tag
- **THEN** the `Release` run runs `mise run ci` in its release checks, builds every target in `dist-workspace.toml` and publishes the GitHub Release

### Requirement: Run the benchmark jobs only for pull requests that change code or benchmark inputs

CI's `build-plugins`, `publication-speed` and `offline-browser` jobs SHALL run only on a pull request for which `mise run pr:needs-benchmarks` prints `true`. The task SHALL print `false` for a release-plz head branch, and for a pull request whose every changed path is under `openspec/`, `logseq-gardener-docs/`, `.rulesync/`, `experiments/` or `licenses/`, or is a Markdown file at the repository root, `LICENSE`, `THIRD_PARTY_LICENSES.txt` or `lefthook.yml`. It SHALL print `true` for any other change. The three jobs SHALL not run on a push to `main`.

#### Scenario: Code change

- **WHEN** a pull request changes `src/main.rs` and an OpenSpec task list
- **THEN** the three benchmark jobs run

#### Scenario: OpenSpec-only change

- **WHEN** a pull request changes only files under `openspec/`
- **THEN** the three benchmark jobs are skipped, and `title` and `ci` run

#### Scenario: Release pull request

- **WHEN** release-plz opens a pull request from a `release-plz-` branch
- **THEN** the three benchmark jobs are skipped

#### Scenario: Merge to main

- **WHEN** a pull request merges into `main`
- **THEN** CI runs `ci` and none of the three benchmark jobs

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
