## MODIFIED Requirements

### Requirement: Build release archives on version tags only

`dist-workspace.toml` SHALL set `pr-run-mode = "skip"`, so the `Release` workflow does not run on a pull request. The required `ci` job SHALL keep checking the dist configuration on each pull request with `dist generate --check` and `dist plan`, through `mise run ci`. On a version tag, the `Release` workflow SHALL run the release checks in `release-checks.yml` alongside the builds of every target in `dist-workspace.toml`, and SHALL create the GitHub Release only when the checks and every build pass. `dist-workspace.toml` SHALL list `release-checks.yml` under `local-artifacts-jobs`, so that every file dist generates stays under `dist generate --check`.

#### Scenario: Pull request

- **WHEN** a pull request is opened or updated
- **THEN** no `Release` run starts, and the `ci` job runs `dist generate --check` and `dist plan`

#### Scenario: Pull request breaks the dist configuration

- **WHEN** a pull request changes `dist-workspace.toml` so that `.github/workflows/release.yml` no longer matches it, or so that `dist plan` fails
- **THEN** the `ci` job fails

#### Scenario: Version tag

- **WHEN** `Prepare release` pushes a `v<version>` tag
- **THEN** the `Release` run runs `mise run ci` in its release checks, builds every target in `dist-workspace.toml` and publishes the GitHub Release

#### Scenario: Release check fails on a version tag

- **WHEN** the release checks fail in the `Release` run for a `v<version>` tag
- **THEN** the `host` job is skipped, and the tag has no GitHub Release
