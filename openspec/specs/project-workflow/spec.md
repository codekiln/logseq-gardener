## Purpose

Define reproducible development tasks and generated agent instructions.

## Requirements

### Requirement: Separate SDK and CLI packages

The project SHALL provide a reusable logseq-gardener-sdk library package and a logseq-gardener CLI package that consumes it and builds the lsg executable.

#### Scenario: Inspect build targets

- **WHEN** a contributor runs cargo metadata and the release build
- **THEN** the metadata identifies the SDK library and the CLI dependency on it, and the build produces lsg

#### Scenario: Use the SDK from Rust

- **WHEN** a Rust application depends on logseq-gardener-sdk without the CLI package
- **THEN** it can compile against the SDK and read its version without pulling in command-line parsing dependencies

### Requirement: Pinned shared workflow

The repository SHALL commit mise.toml, mise.lock, and Cargo.lock, with executable described file tasks using USAGE metadata. Local and CI checks SHALL run the same aggregate task for formatting, warnings-denied Clippy, tests, locked builds, strict OpenSpec validation, RuleSync checks, CLI conformance, and release checks.

#### Scenario: Reproduce CI

- **WHEN** a contributor runs mise install and mise run ci
- **THEN** the pinned tools run every required check and any failed check makes the aggregate fail

### Requirement: Generated agent instructions

The repository SHALL keep agent instructions and OpenSpec skills in RuleSync source, require skill loading and CLI instructions before artifact edits, and validate the generated output and skill versions.

#### Scenario: Stale skill

- **WHEN** the managed OpenSpec version differs from a skill generatedBy value
- **THEN** the skill version check fails and identifies the mismatch

### Requirement: Post-merge OpenSpec cleanup

Contributors SHALL create or reuse a GitHub cleanup sub-issue under each implementation issue, using GitHub's parent-child relationship. The child SHALL identify the implementation PR and exact OpenSpec change, require the implementation PR to be merged before cleanup, and remain open until its separate cleanup PR merges.

#### Scenario: Prepare implementation review

- **WHEN** a contributor submits an implementation PR for an OpenSpec change
- **THEN** its implementation issue has a cleanup child linked to the PR and change, with acceptance criteria for verification, synchronization, archival, validation, and a follow-up PR

#### Scenario: Clean up a merged implementation

- **WHEN** the implementation PR is merged and its change is complete
- **THEN** a contributor verifies the implementation from current main in a separate worktree, syncs every delta capability inline, verifies the resulting requirements before archiving, validates the result, and submits a separate follow-up PR against main

#### Scenario: Discover eligible cleanup

- **WHEN** a contributor or monitor checks for post-merge work
- **THEN** it compares open cleanup children and active OpenSpec changes with live implementation PR merge state, reuses existing cleanup work, and leaves unrelated open implementations active

#### Scenario: Main changes during cleanup

- **WHEN** main advances or a later merged change overlaps a requirement
- **THEN** the contributor preserves later requirements, reconciles the deltas in implementation merge order, repeats synchronization verification after updating the cleanup branch, and stops archival for unresolved contradictions

#### Scenario: Cleanup already exists

- **WHEN** a cleanup PR or archive already exists for the exact change
- **THEN** the contributor reuses the PR or verifies the completed archive and resulting specs before closing the cleanup child, without creating another archive

### Requirement: Checkout build runs as lsg in its checkout

The repository's `mise.toml` SHALL put the checkout's `target/release` directory first on PATH for shells with `mise activate`, `mise exec` and mise tasks. The agent instructions and `CONTRIBUTING.md` SHALL say to test a change with `./target/release/lsg`, and that `command -v lsg` shows which binary a bare `lsg` runs.

#### Scenario: Built checkout

- **WHEN** a contributor runs `mise run build:release` in a checkout and then `mise exec -- lsg version` there
- **THEN** the checkout's `target/release/lsg` runs and reports the version in `Cargo.toml`

#### Scenario: Unbuilt checkout

- **WHEN** a checkout has no `target/release/lsg` and a contributor runs `mise exec -- lsg version` there
- **THEN** the compiled `lsg` of an enclosing checkout runs if that checkout has one, otherwise the installed `lsg` runs, and `mise install`, `mise run` and `mise exec` succeed

#### Scenario: Shell that uses mise shims

- **WHEN** an agent's shell reaches `lsg` through mise's shims directory in a checkout
- **THEN** the agent instructions direct it to `./target/release/lsg` for testing a change

### Requirement: Separate language server package

The workspace SHALL provide a `logseq-gardener-lsp` library package that holds the Language Server Protocol code and depends on the SDK. The CLI package SHALL depend on it for `lsg lsp`. The SDK SHALL build without it and without any protocol dependency. The package SHALL be unpublished and SHALL produce no release artifact of its own; releases SHALL give it the same version as the CLI and the SDK.

#### Scenario: Use the SDK without the server

- **WHEN** a Rust application depends on logseq-gardener-sdk alone
- **THEN** its dependency tree holds no `lsp-server`, `lsp-types` or `notify` package

#### Scenario: Plan a release

- **WHEN** a contributor runs `mise run release:check`
- **THEN** the release plan builds `lsg` as its only application and the check passes

### Requirement: Check a requirement that names pages against Logseq's app

`.rulesync/rules/logseq-parity.md` SHALL say that parity follows what the Logseq 0.10.15 app shows when Logseq's export and app disagree, SHALL link Logseq/Concept/Logical-Page for when a page exists, SHALL list the page cases a requirement that names pages must cover or explain, and SHALL say to search every capability for a missing case before closing its bug. `openspec/config.yaml` SHALL give the spec artifact rules that point to that file.

#### Scenario: Writing a spec
- **WHEN** an agent runs `openspec instructions specs --change <name>`
- **THEN** the instructions' rules name `.rulesync/rules/logseq-parity.md`

#### Scenario: Generated agent rules
- **WHEN** a contributor runs `rulesync generate`
- **THEN** each tool's generated rules include the Logseq parity rule

### Requirement: One command sets up a checkout

`mise run setup` SHALL install the pinned tools, install the lefthook Git hooks, generate the AI configuration from `.rulesync/` and fetch the locked Rust dependencies, in that order, and SHALL be safe to run again. `README.md`, `CONTRIBUTING.md` and the generated agent instructions SHALL say to run it once in a fresh clone, and that a new worktree of a set-up clone needs nothing.

#### Scenario: A fresh clone
- **WHEN** a contributor clones the repository and runs `mise run setup`
- **THEN** the hooks are installed, the generated AI configuration matches `.rulesync/`, and `mise run ci` needs no further setup step

#### Scenario: A new worktree of a set-up clone
- **WHEN** a contributor adds a worktree to a clone where `mise run setup` has run
- **THEN** the shared Git hooks generate the AI configuration on checkout, and the worktree needs no setup step

#### Scenario: Run again
- **WHEN** `mise run setup` runs in a checkout it has already set up
- **THEN** it finishes without error and changes no tracked file
