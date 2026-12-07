## 1. Release workflow

- [x] 1.1 Set `pr-run-mode = "plan"` and `cache-builds = true` in `dist-workspace.toml`, run `mise run dist:generate`, and confirm `release.yml` is unchanged
- [x] 1.2 Skip the `checks` job of `release-checks.yml` on a pull request

## 2. Benchmark jobs

- [x] 2.1 Add `.mise/tasks/pr/needs-benchmarks`, which prints `true` or `false` from the changed paths and the head branch
- [x] 2.2 Add `.mise/tasks/pr/needs-benchmarks-test` with the spec's cases and run it from `.mise/tasks/ci`
- [x] 2.3 Add the `changes` job to `ci.yml`, and run `build-plugins`, `publication-speed` and `offline-browser` only when its output is `true`

## 3. Runs and schedule

- [x] 3.1 Add the pull request concurrency group to `ci.yml` and `docs-site.yml`
- [x] 3.2 Add `.github/workflows/platform-builds.yml`

## 4. Documentation and checks

- [x] 4.1 Update the GitHub Actions table in `lsg/Ref/Project Checks`
- [x] 4.2 Run `mise run openspec:validate` and `mise run ci`
