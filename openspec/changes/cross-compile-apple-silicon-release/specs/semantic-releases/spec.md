## ADDED Requirements

### Requirement: Apple silicon archive builds on the Intel Mac runner

`dist-workspace.toml` SHALL build the `aarch64-apple-darwin` archive on the `macos-15-intel` runner with host `x86_64-apple-darwin`, so a version tag's `Release` run uses no Apple silicon runner.

#### Scenario: Plan a release

- **WHEN** dist plans a release
- **THEN** the `aarch64-apple-darwin` build in the artifacts matrix runs on `macos-15-intel` with host `x86_64-apple-darwin`

#### Scenario: Apple silicon runners are unavailable

- **WHEN** a version tag is pushed while GitHub's Apple silicon runner queue takes no jobs
- **THEN** the `Release` run builds the `aarch64-apple-darwin` archive and publishes the release
