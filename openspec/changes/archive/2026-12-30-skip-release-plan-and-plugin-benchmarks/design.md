## Context

[PR #999](https://github.com/codekiln/logseq-gardener/pull/999) cut the minutes that [Issue #998](https://github.com/codekiln/logseq-gardener/issues/998) measured in early December. A week of runs from December 23 to 29, 2026, measured the same way from the jobs API with each job rounded up to whole minutes, used 13,162 Linux, 583 macOS and 161 Windows minutes across 2,247 runs, against 24,591, 3,091 and 1,456 across 1,454 runs before.

| Workflow, event | Runs | Linux minutes | Cancelled minutes |
| --- | --- | --- | --- |
| CI, pull request | 295 | 8,096 | 1,157 |
| Book rehearsal, pull request | 214 | 1,343 | 230 |
| CI, push to `main` | 95 | 923 | 0 |
| Docs site, pull request | 294 | 592 | 59 |
| Release, version tag | 25 | 536 (plus 583 macOS, 161 Windows) | 125 |
| Book rehearsal, push to `main` | 54 | 439 | 0 |
| Pull request text | 345 | 352 | 75 |
| Docs site, push to `main` | 95 | 304 | 0 |
| Release, pull request | 294 | 295 | 0 |
| Release retry | 276 | 22 | 0 |
| Other workflows | 260 | 260 | 0 |

The benchmark jobs used 5,487 of CI's pull request minutes, and `build-plugins` alone 3,723. Most cancelled minutes came from the Journal conflicts workflow pushing to pull requests while their checks ran; [PR #1948](https://github.com/codekiln/logseq-gardener/pull/1948) fixed that on December 30, after the measured week, as [Issue #1944](https://github.com/codekiln/logseq-gardener/issues/1944) asked.

The branch protection on `main` requires `title` and `ci`. Neither changes here.

## Goals / Non-Goals

**Goals:**

- Stop runs that repeat a check another required job already makes.
- Skip benchmark runs whose result cannot change.

**Non-Goals:**

- Change what runs on `main` or on a version tag.
- Make a benchmark shorter or less exact, such as fewer `build-plugins` rounds. [Issue #1256](https://github.com/codekiln/logseq-gardener/issues/1256) chose five rounds so that a noisy runner does not fail a pull request.
- Path-filter the Docs site workflow on pull requests. The paths that cannot change the site account for about 20 minutes a week.
- Narrow the Book rehearsal's paths. It plays lessons against lsg and the plugin, so most of its paths matter.

## Decisions

### Skip the Release workflow on pull requests

dist's `pr-run-mode = "skip"` removes the `pull_request` trigger from the generated `release.yml`. `mise run ci`, which the required `ci` job runs, already calls `mise run release:check`, which runs `dist generate --check` and `dist plan`. The plan job on a pull request therefore found nothing that `ci` would not. Skipping also stops the `Release retry` workflow from starting after each pull request's `Release` run.

Alternative considered: keep `plan` and add a path filter. dist owns `release.yml` and `dist generate --check` would reject a hand edit, so a filter is not available without leaving dist's generator.

### Add paths that no benchmark reads to the no-benchmark list

The benchmark jobs build lsg from `src/` and `crates/` and run tasks under `.mise/tasks/{parity,offline,task-classes,search,properties,plugins,readable,lsp}` on fixtures under `tests/fixtures/` and `tests/page-search/`. None of them reads the Neovim plugin, its tests or agent tooling, and lsg embeds no file from those paths. A Rust integration test file in `tests/` compiles only under `cargo test`.

The list stays a list of exceptions: any path not on it, a new folder included, still runs the benchmarks. That keeps the original safety choice from PR #999. On the measured week, the new exceptions would have skipped 30 runs and about 1,080 minutes. The saving is smaller than the plugin's share of pull requests, because many plugin pull requests also change the language server in `crates/`.

Alternative considered: list the paths that do need benchmarks. That list would have to grow with every new benchmark input, and a missed input would skip a benchmark silently.

## Risks / Trade-offs

- [A future benchmark reads a file under a newly excluded path] → The `needs-benchmarks` script's comment and the Project Checks page name the excluded paths, and the script's test covers each one; a change that adds a benchmark input reviews the list.
- [A pull request breaks the release workflow in a way `dist plan` does not catch] → The same risk existed with the plan job, which runs the same `dist plan`. The version tag run still runs every build, and `Platform builds` builds macOS and Windows weekly.
