## Why

codekiln asked to stop spending GitHub's macOS minutes where they do not matter, and most of them go to building release archives on every push to a pull request. Today the Release workflow builds archives for Intel macOS, Apple silicon macOS, Windows and Linux on each of those pushes, and CI runs the `build-plugins`, `publication-speed` and `offline-browser` benchmarks on every pull request and again on `main`, even when the pull request changes only plans or documentation. After this change, CI's `ci` job builds and tests `lsg` on Linux only for each pull request. The Release workflow builds the macOS and Windows archives when `Prepare release` pushes a version tag, a weekly workflow builds `lsg` on macOS and Windows, and the benchmarks run only for pull requests that change code or benchmark inputs. GitHub counts a macOS minute as ten Linux minutes, and from December 2 to 7, 2026, this repository used about 3,090 macOS, 1,460 Windows and 24,600 Linux minutes; the design's Context breaks them down. Dropping the Intel macOS target would cut more and is left to codekiln. [Issue #998 Cut the GitHub Actions minutes that pull requests and merges use](https://github.com/codekiln/logseq-gardener/issues/998) asked for the change.

## What Changes

- `dist-workspace.toml` changes `pr-run-mode` from `"upload"` to dist's default, `"plan"`, and sets `cache-builds = true`. On a pull request, the `Release` workflow plans the release and builds no archive; on a version tag, it builds every archive as before, with the Rust build cache.
- `release-checks.yml` skips `mise run ci` on a pull request, where the required CI `ci` job already runs it. A version tag still runs it before any archive is built.
- CI's `build-plugins`, `publication-speed` and `offline-browser` jobs run only on pull requests that change code or benchmark inputs. A new task, `mise run pr:needs-benchmarks`, reads a pull request's changed paths and head branch and prints `true` when the jobs need to run; `mise run ci` tests it with `mise run pr:needs-benchmarks-test`. Pushes to `main` and release-plz pull requests skip the three jobs.
- CI and Docs site cancel a pull request's older run when a newer push arrives. Runs on `main` finish.
- A new `Platform builds` workflow builds `lsg` on macOS and Windows each Monday and on demand.
- [lsg/Ref/Project Checks](https://github.com/codekiln/logseq-gardener/blob/main/logseq-gardener-docs/pages/lsg___Ref___Project%20Checks.md) describes when each workflow and job runs.

## Capabilities

### New Capabilities

- `ci-workflow-runs`: which GitHub Actions jobs run for a pull request, a push to `main`, a version tag and the weekly schedule.

### Modified Capabilities

None. The `build-time-contributions` and `publication-speed` specs say what their CI jobs check when they run, and the `semantic-releases` spec requires the release checks to pass before a tag publishes. This change leaves all three specs as they are.

## Impact

- `.github/workflows/ci.yml`, `docs-site.yml`, `release-checks.yml` and the new `platform-builds.yml`. `release.yml` is unchanged, because dist reads the run mode from the plan.
- `dist-workspace.toml`, `.mise/tasks/pr/needs-benchmarks`, `.mise/tasks/pr/needs-benchmarks-test` and `.mise/tasks/ci`.
- `logseq-gardener-docs/pages/lsg___Ref___Project Checks.md`.
- Expected use, from the same week's runs: Linux about 8,700 minutes, macOS about 640, Windows about 300. The remaining macOS minutes are the builds of version tags.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Don't Repeat Yourself DRY](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Don't%20Repeat%20Yourself%20DRY.md)
- [dist's `pr-run-mode` setting](https://axodotdev.github.io/cargo-dist/book/reference/config.html#pr-run-mode)
- [GitHub's per-minute rates for each runner](https://docs.github.com/en/billing/reference/actions-runner-pricing)
