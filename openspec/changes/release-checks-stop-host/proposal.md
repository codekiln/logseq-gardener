## Why

When the release checks fail on a version tag, the `Release` workflow still creates a GitHub Release, with `dist-manifest.json` as its only file. v0.0.257 and v0.0.258 were published that way ([Issue #2044](https://github.com/codekiln/logseq-gardener/issues/2044)), and anyone who ran `mise use -g github:codekiln/logseq-gardener` then got no archive for their platform.

## What Changes

- Run `release-checks.yml` as a dist `local-artifacts-jobs` entry instead of a `plan-jobs` entry. dist then makes the `host` job, which creates the GitHub Release, need the checks and stop when they fail.
- The checks run alongside the archive builds instead of before them, so a release that passes its checks publishes sooner.
- The How To for running a release says what a failed check leaves behind and how to recover.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ci-workflow-runs`: on a version tag, the release checks run alongside the builds, and a failed check leaves the tag with no GitHub Release.

## Impact

- `dist-workspace.toml`, `.github/workflows/release-checks.yml`, and the generated `.github/workflows/release.yml`.
- `logseq-gardener-docs/pages/lsg___How-To___Run-a-Release.md`.
- The macOS and Windows builds still run when a check fails, as they did before the checks were added.
