## Why

A version tag should become a GitHub release without anyone watching it. Since v0.0.180, the Apple silicon build has often sat in GitHub's Apple silicon runner queue until GitHub cancelled it, so the tag got no release until someone reran the job, sometimes hours and several attempts later. The Intel Mac build has got a runner every time. Rust can build an Apple silicon binary on an Intel Mac, and dist can run that build on the Intel runner, so the release no longer depends on the Apple silicon queue. Retrying the job would still depend on that queue. The weak point is that GitHub plans to retire its Intel Mac image in fall 2027. The design's Context lists the failed runs and the options.

## What Changes

- The Release workflow builds the `aarch64-apple-darwin` archive on the `macos-15-intel` runner, cross-compiling it, instead of on `macos-15`.
- The weekly Platform builds workflow builds the Apple silicon binary the same way, checks that it is arm64 and signed, and keeps it as a workflow artifact for a check on an Apple silicon Mac.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `semantic-releases`: the Apple silicon archive is built on the Intel Mac runner.
- `ci-workflow-runs`: Platform builds cross-compiles Apple silicon on the Intel Mac runner and checks the binary.

## Impact

- `dist-workspace.toml`: `[dist.github-custom-runners]` names `macos-15-intel` with host `x86_64-apple-darwin` for `aarch64-apple-darwin`. The generated `release.yml` is unchanged, because dist reads runners from its plan.
- `.github/workflows/platform-builds.yml`.
- Readers download the same `logseq-gardener-aarch64-apple-darwin.tar.xz` archive as before.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
