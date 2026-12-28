## ADDED Requirements

### Requirement: Rerun release jobs that no runner took

When a `Release` run started by a version tag fails, a `Release retry` workflow SHALL rerun the run's failed jobs if every job that did not succeed or get skipped was cancelled with no runner and no steps, wait for the run to finish, and repeat until the run has had four attempts. It SHALL rerun nothing when a job failed, or was cancelled, after a runner took it, and nothing when a person cancelled the run.

#### Scenario: A macOS build gets no runner

- **WHEN** GitHub cancels a tag's macOS build job before any runner takes it, and every other build succeeds
- **THEN** `Release retry` reruns the cancelled job and the jobs that depend on it, and the release is published once a runner takes the job

#### Scenario: A build fails on a runner

- **WHEN** a tag's Release run has a job that failed after a runner took it
- **THEN** `Release retry` reruns nothing and fails, so a person looks at the failure

#### Scenario: A person cancels the run

- **WHEN** a person cancels a tag's Release run while macOS builds are still queued
- **THEN** `Release retry` does not run

#### Scenario: A pull request's Release run

- **WHEN** the `Release` workflow runs in plan mode on a pull request
- **THEN** `Release retry` does not run

### Requirement: Apple silicon archive builds on the Intel Mac runner

`dist-workspace.toml` SHALL build the `aarch64-apple-darwin` archive on the `macos-15-intel` runner with host `x86_64-apple-darwin`, so both macOS archives use one runner queue.

#### Scenario: Plan a release

- **WHEN** dist plans a release
- **THEN** the `aarch64-apple-darwin` build in the artifacts matrix runs on `macos-15-intel` with host `x86_64-apple-darwin`
