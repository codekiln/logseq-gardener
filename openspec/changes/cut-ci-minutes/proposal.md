## Why

From December 2 to 7, 2026, this repository's Actions jobs ran about 24,600 Linux, 3,090 macOS and 1,460 Windows minutes, most of codekiln's account. Public repositories do not pay, but GitHub counts a macOS minute as ten Linux ones, and codekiln asked to stop spending macOS minutes where they do not matter. Two habits use most of it: every pull request push builds the release archives for four platforms, and three benchmark jobs, one of them 28 minutes long, run on every pull request and again on `main`, including pull requests that only plan or document. The Linux build of a pull request already shows almost every build failure, so the other platforms can wait for a version tag and a weekly build. The design's Context gives the measurements; the close alternative, dropping the Intel macOS target, is left to codekiln. [Issue #998](https://github.com/codekiln/logseq-gardener/issues/998) scopes the change.

## What Changes

- `dist-workspace.toml` sets `pr-run-mode = "plan"`, dist's default, and `cache-builds = true`. A pull request's `Release` run plans the release and builds no archive; a version tag builds every archive as before, with the Rust build cache.
- `release-checks.yml` skips `mise run ci` on a pull request, where the required CI `ci` job already runs it. A version tag still runs it before any archive is built.
- CI's `build-plugins`, `publication-speed` and `offline-browser` jobs run only on pull requests whose changes can change the `lsg` they measure. A new task, `mise run pr:benchmarks`, decides from the changed paths and the head branch, and `mise run ci` tests it with `mise run pr:benchmarks-test`. Pushes to `main` and release-plz pull requests skip the three jobs.
- CI and Docs site cancel a pull request's older run when a newer push arrives. Runs on `main` finish.
- A new `Platform builds` workflow builds `lsg` on macOS and Windows each Monday and on demand.
- `lsg/Ref/Project Checks` describes when each workflow and job runs.

## Capabilities

### New Capabilities

- `ci-workflow-runs`: which GitHub Actions jobs run for a pull request, a push to `main`, a version tag and the weekly schedule.

### Modified Capabilities

None. `build-time-contributions` and `publication-speed` describe what their CI jobs check when they run, and `semantic-releases` requires the checks before a tag publishes; this change keeps both.

## Impact

- `.github/workflows/ci.yml`, `docs-site.yml`, `release-checks.yml` and the new `platform-builds.yml`. `release.yml` is unchanged, because dist reads the run mode from the plan.
- `dist-workspace.toml`, `.mise/tasks/pr/benchmarks`, `.mise/tasks/pr/benchmarks-test` and `.mise/tasks/ci`.
- `logseq-gardener-docs/pages/lsg___Ref___Project Checks.md`.
- Expected use, from the same week's runs: Linux about 8,700 minutes, macOS about 640, Windows about 300. The remaining macOS minutes are the builds of version tags.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Don't Repeat Yourself DRY](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Don't%20Repeat%20Yourself%20DRY.md)
- [dist's `pr-run-mode` setting](https://axodotdev.github.io/cargo-dist/book/reference/config.html#pr-run-mode)
- [GitHub's per-minute rates for each runner](https://docs.github.com/en/billing/reference/actions-runner-pricing)
