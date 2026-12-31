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

### Requirement: One command builds and tries a checkout in LazyVim

The repository SHALL provide `mise run nvim:try`, which builds the checkout's `lsg`, copies a Logseq garden into `.try/gardens/` inside the checkout, and starts Neovim there with LazyVim, the checkout's Neovim plugin and the checkout's `target/release` first on PATH. It SHALL keep mise on its own data, cache, state and config folders while LazyVim's `XDG_*` folders point at the profile. It SHALL leave the build in `target/release` and keep Neovim's profile in `.try/lazyvim-check/`, and write nothing outside the checkout except through Git's shared clone and Cargo. With `--lua <file>` it SHALL run the Lua file headless on the page and exit with its result.

#### Scenario: Try a change on a garden

- **WHEN** an agent runs `mise run nvim:try --garden <garden> --lua <file> <page>` in a worktree
- **THEN** `lsg lsp` attaches to the page from the worktree's `target/release/lsg`, the plugin loads from the worktree, and the garden copy is under `.try/gardens/`

#### Scenario: The build was deleted

- **WHEN** `target/release/lsg` is missing and an agent runs `mise run nvim:try`
- **THEN** the task builds `lsg` before it starts Neovim

### Requirement: A diagnostic lists the ways to build and try

The repository SHALL provide `mise run try:doctor`, which prints the paved commands, what runs with no person and what stops at a person, and the newest lessons from `.paved/build-and-try/lessons.md`. It SHALL warn when `target/` or another top-level entry of the checkout is a link that resolves outside the checkout. Given paths as arguments, it SHALL report each path that resolves outside the checkout once links are followed, whether or not the path exists yet. It SHALL exit 1 with the command that fixes the problem when the checkout has no build, the build is older than the source, or a given path resolves outside the checkout, and exit 0 otherwise.

#### Scenario: No build yet

- **WHEN** a checkout has no `target/release/lsg` and an agent runs `mise run try:doctor`
- **THEN** it prints `mise run build:release` as the fix and exits 1

#### Scenario: Ready to try

- **WHEN** the build is newer than the source
- **THEN** the doctor exits 0 and prints the commands, the guards and the newest lessons

#### Scenario: A path under a linked target folder

- **WHEN** `target/` links outside the checkout and an agent runs `mise run try:doctor target/parity-before.log`
- **THEN** the doctor names the folder outside the checkout that the path resolves to, says to write under `.try/` instead, and exits 1

#### Scenario: A path inside the checkout

- **WHEN** an agent runs `mise run try:doctor .try/parity-before.log` in a checkout with a current build
- **THEN** the doctor reports that the path stays inside the checkout and exits 0

### Requirement: The build-and-try layer records guidance and lessons

The repository SHALL keep `.paved/build-and-try/` under version control, with `README.md` listing the commands, `guards.md` saying what stops at a person and why, and `lessons.md` holding dated lessons, newest first, each with a symptom, a cause, the paved way and a link. The agent instructions SHALL name `mise run nvim:try` and `mise run try:doctor`, and say to add a lesson when a try surprises the agent.

#### Scenario: An agent learns something new

- **WHEN** an agent's try meets a problem the lessons do not cover
- **THEN** the agent instructions direct it to add an entry at the top of `lessons.md` in the pull request it is on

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

### Requirement: Repository tasks write their own output inside the checkout

Each repository task and script that writes output of its own, such as a report, a published site, a downloaded export or an editor profile, SHALL write it by default under `.try/` in the checkout, a folder Git ignores. A task SHALL leave `target/` to Cargo, because `target/` can be a link to a build cache outside the checkout, where a write that an agent starts asks a person for approval. A task that produces release archives MAY keep Cargo's `target/distrib` default when it accepts another output directory.

#### Scenario: Parity output stays in the worktree

- **WHEN** an agent runs a parity task in a worktree whose `target/` links outside it
- **THEN** the task writes its run under `.try/parity/`, and the agent can read the report without a permission prompt

#### Scenario: Cargo output unchanged

- **WHEN** a task builds `lsg`
- **THEN** the build is still at `target/release/lsg`

### Requirement: A pull request logs its work in an entry file of its own

A pull request that logs its work in the docs journal SHALL add the entry as a new file, `logseq-gardener-docs/.journal-entries/<YYYY_MM_DD>/<branch>.md`, holding one or more top-level blocks, and SHALL leave the journals in `logseq-gardener-docs/journals/` unchanged. `mise run docs:journal-fold` SHALL append each entry file to the end of `logseq-gardener-docs/journals/<YYYY_MM_DD>.md`, creating the journal when it has no file, ordering a day's entries by the first-parent commit that added each file and putting uncommitted entries last, and SHALL delete each entry file it appends. The fold SHALL change nothing when any entry file is outside a folder named for a real day, is not Markdown, or does not start with `- `. Once a day the Journal fold workflow SHALL run the fold on `main` and open or update a pull request with the result that merges itself when its checks pass. `mise run docs:check` SHALL fail on an entry file the fold would refuse, and on an entry that repeats a top-level block of its day's journal or of another entry for that day.

#### Scenario: Two pull requests that each add an entry

- **WHEN** two branches each add an entry file for the same day and both merge into `main`
- **THEN** neither merge reports a conflict, and after the fold the day's journal ends with the entry of the pull request that merged first, followed by the other

#### Scenario: Merge order, not commit date

- **WHEN** a branch whose commit is older merges after a branch whose commit is newer
- **THEN** the fold appends the older commit's entry second

#### Scenario: An entry the fold can't place

- **WHEN** an entry file sits directly in `.journal-entries/`, in a folder such as `2026_13_01`, or starts with prose instead of `- `
- **THEN** `mise run docs:check` names the file and the fold appends nothing

#### Scenario: An entry that repeats the journal

- **WHEN** an entry file holds a block that its day's journal already holds
- **THEN** `mise run docs:check` names the entry's line and the journal line it repeats

#### Scenario: The daily fold

- **WHEN** the Journal fold workflow runs and `main` holds entry files
- **THEN** it opens or updates one pull request that appends them to their journals and deletes them, and turns on squash auto-merge for it
