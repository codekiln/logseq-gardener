## Context

In the week of December 2 to 7, 2026, building release archives on pull requests used 80% of this repository's macOS minutes, and the three benchmark jobs used about two thirds of its Linux minutes, mostly on pull requests that could not change a benchmark result and on pushes to `main` that repeated a pull request's measurements. The table counts every job of the 1,454 runs that week, read from the GitHub jobs API and rounded up to whole minutes the way GitHub bills them.

| Workflow, event | Linux | macOS | Windows |
| --- | --- | --- | --- |
| CI, pull request | 11,610 | 0 | 0 |
| CI, push to `main` | 7,981 | 0 | 0 |
| Release, pull request | 2,894 | 2,458 | 1,166 |
| Release, version tag | 797 | 633 | 290 |
| Docs site, both | 1,117 | 0 | 0 |
| Prepare release | 192 | 0 | 0 |
| Total | 24,591 | 3,091 | 1,456 |

- `build-plugins` takes about 28 minutes, nearly all of it spent building a pinned commit of codekiln's encode garden five times for each plugin setup it compares. It ran 466 times, for 13,160 minutes.
- `publication-speed` (about 5.5 minutes) and `offline-browser` (about 2) add 3,510 minutes.
- The Release workflow on a pull request built four archives: Intel macOS (6.1 minutes), Apple silicon macOS (3.3), Windows (4.5) and Linux (2.2), and ran `mise run ci` a second time in `custom-release-checks` (5.6). That is 80% of the macOS minutes.
- Of the 195 pull requests that week, release-plz opened 59, which change only versions and the changelog, and 61 changed only `openspec/`. 185 of the 275 pull request CI runs were for pull requests that could not change a benchmark result.
- release-plz released 59 versions that week, each after one of its release pull requests merged, and the Release workflow's builds of those versions used the remaining 633 macOS minutes.
- Branch protection on `main` requires the `title` and `ci` checks and requires a pull request's branch to be up to date with `main`. After each merge, someone has to merge `main` into every other open pull request's branch before that pull request can merge, and each of those pushes runs CI again.

## Goals / Non-Goals

**Goals:**

- Spend macOS and Windows minutes only on version tags and a weekly build.
- Run the benchmarks once for each change to code or benchmark inputs, on its pull request.
- Keep every check that `main` requires, and every check a version tag runs before it publishes.

**Non-Goals:**

- Releasing less often, for example by running release-plz on a schedule, which would also cut the tag builds. codekiln decides this separately.
- Dropping the Intel macOS target, which takes about 6 of each tag's 10 macOS minutes. codekiln decides this separately.
- Caching the Rust build in the CI jobs, which would shorten every Linux job and belongs in its own change.

## Decisions

### Build release archives on version tags only

On a pull request, dist, the tool that generates `release.yml` and builds the release archives, now only plans the release, and it builds the archives when a version tag is pushed. This repository had set `pr-run-mode = "upload"`, which builds and keeps every archive on each pull request, and this change sets dist's default, `"plan"`. The `plan` job still runs on every pull request and fails on a broken dist configuration, and `mise run ci` runs `mise run dist:check`, which also runs `dist plan`. A path filter in `release.yml` would have needed a hand edit of that generated file, and `mise run dist:check` fails on a hand edit. dist skips its Rust build cache in plan mode, so `cache-builds = true` keeps the cache for tag builds.

### Skip the release checks on a pull request

On a pull request, `release-checks.yml` no longer repeats the `mise run ci` that the required CI `ci` job already runs. `release.yml` calls `release-checks.yml` as a reusable workflow, and a called workflow sees the event that started its caller, so `if: github.event_name != 'pull_request'` skips the checks on pull requests only. On a tag, `build-local-artifacts` still waits for the checks to pass.

### Run the benchmarks only when a pull request changes code or benchmark inputs

A new `changes` job runs `.mise/tasks/pr/needs-benchmarks` on each pull request, and the three benchmark jobs run only when the script prints `true`. The script prints `false` for a release-plz branch, and for a pull request that changes only paths that cannot change `lsg` or the benchmark inputs: `openspec/`, `logseq-gardener-docs/`, `.rulesync/`, `experiments/`, `licenses/`, Markdown files at the root, `LICENSE`, `THIRD_PARTY_LICENSES.txt` and `lefthook.yml`. For any other path, a new folder included, the script prints `true`, so a path missing from the list costs minutes and never hides a regression. The `changes` job checks out the merge commit with its first parent, the base branch, so the script can list the changed paths, and it runs the script without installing mise. GitHub reports a job skipped by its `if` as passed, and none of the three benchmark jobs is required.

A path filter on the workflow's `on:` was the alternative. It would skip the required `ci` and `title` checks too, and a required check that never starts blocks the merge.

### Skip the benchmarks on `main`

A push to `main` is the merge of a pull request that was up to date with `main`, so its benchmarks would measure the same `lsg` again. New publication speed rows never came from `main`: a contributor records them from a pull request's `publication-speed` artifact, as [lsg/Ref/Publication Speed](https://github.com/codekiln/logseq-gardener/blob/main/logseq-gardener-docs/pages/lsg___Ref___Publication%20Speed.md) describes, so skipping the benchmarks on `main` loses no measurement.

### Cancel a pull request's older run when a newer push arrives

When a new push to a pull request starts CI and Docs site runs, GitHub cancels the runs still going for the older push. Each workflow names its concurrency group after the pull request number, or after the commit for any other run, so runs for pushes to `main` never cancel each other and every push to `main` is checked. The Pages deployment keeps its own `pages` group. dist generates the Release workflow, so this change leaves that workflow alone; on a pull request it now runs only the `plan` job, about a minute.

### Build on macOS and Windows each week

`Platform builds` runs `cargo build --release --locked` on `macos-15` and `windows-2022`, the runners dist picks for those targets, each Monday and on demand. It catches a build failure on those platforms within a week rather than at a tag. It builds for Apple silicon only; the Release workflow builds Intel macOS when a version tag is pushed.

## Risks / Trade-offs

- [Someone merges a change that breaks only the macOS or Windows build, and the Release workflow fails on the next version tag.] → The weekly `Platform builds` run, or a run started by hand, shows the failure first in most weeks. When a tag's build fails on code, that tag gets no GitHub Release, as [lsg/How To/Run a Release](https://github.com/codekiln/logseq-gardener/blob/main/logseq-gardener-docs/pages/lsg___How%20To___Run%20a%20Release.md) describes, and the fix goes out in the next release.
- [A path the script treats as documentation does change a benchmark.] → The list holds plans, documentation, agent configuration, license texts, `lefthook.yml` and `experiments/`. No CI job runs the measurement scripts in `experiments/`; people run them by hand. The parser tests in `crates/logseq-gardener-sdk/tests/` read fixture files from experiments archived under `openspec/changes/archive/`, and the required `ci` job runs those tests on every pull request, so a change there is still tested. `mise run pr:needs-benchmarks-test`, which `mise run ci` runs, checks the script's answer for code, documentation, workflow and release-plz changes.
- [The estimate assumes the same mix of pull requests.] → The estimate replays the measured week under the new rules. It leaves out the runs a newer push would now cancel, so actual use should come in lower.

## Migration Plan

Merge the pull request. The required checks keep their names, and the Release workflow builds the next version tag's archives as before. To build archives on every pull request again, revert the merge.
