## MODIFIED Requirements

### Requirement: Build release archives on version tags only

`dist-workspace.toml` SHALL set `pr-run-mode = "skip"`, so the `Release` workflow does not run on a pull request. The required `ci` job SHALL keep checking the dist configuration on each pull request with `dist generate --check` and `dist plan`, through `mise run ci`. On a version tag, the `Release` workflow SHALL run the release checks in `release-checks.yml` and then build every target in `dist-workspace.toml`.

#### Scenario: Pull request

- **WHEN** a pull request is opened or updated
- **THEN** no `Release` run starts, and the `ci` job runs `dist generate --check` and `dist plan`

#### Scenario: Pull request breaks the dist configuration

- **WHEN** a pull request changes `dist-workspace.toml` so that `.github/workflows/release.yml` no longer matches it, or so that `dist plan` fails
- **THEN** the `ci` job fails

#### Scenario: Version tag

- **WHEN** `Prepare release` pushes a `v<version>` tag
- **THEN** the `Release` run runs `mise run ci` in its release checks, builds every target in `dist-workspace.toml` and publishes the GitHub Release

### Requirement: Run the benchmark jobs only for pull requests that change code or benchmark inputs

CI's `build-plugins`, `publication-speed`, `offline-browser` and `lsp-replay` jobs SHALL run only on a pull request for which `mise run pr:needs-benchmarks` prints `true`. The task SHALL print `false` for a release-plz head branch, and for a pull request whose every changed path is one of these:

- under `openspec/`, `logseq-gardener-docs/`, `.rulesync/`, `.claude/`, `.agents/`, `.paved/`, `experiments/` or `licenses/`;
- the Neovim plugin: under `lua/`, `plugin/` or `doc/`, or `lazy.lua` or `build.lua`;
- the Neovim plugin's tests and tasks: under `tests/nvim/`, `tests/clipboard-stand-in/`, `.mise/tasks/nvim/`, `.mise/tasks/work/` or `.mise/tasks/try/`;
- a Rust integration test file directly in `tests/`, such as `tests/lsp_completion.rs`;
- a Markdown file at the repository root, `LICENSE`, `THIRD_PARTY_LICENSES.txt` or `lefthook.yml`.

It SHALL print `true` for any other change, including a file under `tests/fixtures/` or `tests/page-search/`, which the benchmarks or lsg read. These jobs SHALL not run on a push to `main`.

#### Scenario: Code change

- **WHEN** a pull request changes `src/main.rs` and an OpenSpec task list
- **THEN** the benchmark jobs run

#### Scenario: OpenSpec-only change

- **WHEN** a pull request changes only files under `openspec/`
- **THEN** the benchmark jobs are skipped, and `title` and `ci` run

#### Scenario: Neovim plugin change

- **WHEN** a pull request changes only `lua/lsg/init.lua`, `tests/nvim/lsg_spec.lua` and `doc/lsg.txt`
- **THEN** the benchmark jobs are skipped

#### Scenario: Neovim plugin and language server change

- **WHEN** a pull request changes `lua/lsg/init.lua` and a file under `crates/`
- **THEN** the benchmark jobs run

#### Scenario: Benchmark fixture change

- **WHEN** a pull request changes only a file under `tests/fixtures/`
- **THEN** the benchmark jobs run

#### Scenario: Release pull request

- **WHEN** release-plz opens a pull request from a `release-plz-` branch
- **THEN** the benchmark jobs are skipped

#### Scenario: Merge to main

- **WHEN** a pull request merges into `main`
- **THEN** CI runs `ci` and none of the benchmark jobs
