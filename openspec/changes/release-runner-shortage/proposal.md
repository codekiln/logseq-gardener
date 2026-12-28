## Why

A version tag should become a GitHub release without anyone watching it. Since v0.0.180, GitHub has often cancelled a macOS build in the Release run because no runner took it within 15 minutes, and the tag then had no release until someone reran the job. This has happened in both macOS queues: Apple silicon in five releases and Intel in v0.0.189. Moving a build to another queue lowers the odds but cannot remove them, so the fix reruns any job that no runner took, and leaves a job that failed on a runner for a person. The Apple silicon build also moves to the Intel queue, which has starved less often. The weak point is that GitHub retires its Intel Mac image in fall 2027. The design's Context lists the runs and options.

## What Changes

- A new `Release retry` workflow runs when a tag's Release run fails. It reruns the jobs that GitHub cancelled before any runner took them, waits for the run, and repeats until the run has had four attempts. A job that failed on a runner, or a run a person cancelled, stops it.
- A new `release:rerun-starved` task does that work, with `release:rerun-starved-test` in `mise run ci`.
- The Release workflow builds the `aarch64-apple-darwin` archive on the `macos-15-intel` runner, cross-compiling it, instead of on `macos-15`.
- The weekly Platform builds workflow builds the Apple silicon binary the same way, checks that it is arm64 and signed, and keeps it as a workflow artifact.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `semantic-releases`: a tag's Release run reruns jobs that no runner took, and the Apple silicon archive is built on the Intel Mac runner.
- `ci-workflow-runs`: Platform builds cross-compiles Apple silicon on the Intel Mac runner and checks the binary.

## Impact

- New `.github/workflows/release-retry.yml`, `.mise/tasks/release/rerun-starved`, its test and fixtures under `tests/fixtures/release-jobs/`.
- `dist-workspace.toml`: `[dist.github-custom-runners]` names `macos-15-intel` with host `x86_64-apple-darwin` for `aarch64-apple-darwin`. The generated `release.yml` is unchanged.
- `.github/workflows/platform-builds.yml`.
- Readers download the same archives as before.

## Citations

- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
