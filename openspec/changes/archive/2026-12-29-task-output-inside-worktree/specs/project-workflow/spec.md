## ADDED Requirements

### Requirement: Repository tasks write their own output inside the checkout

Each repository task and script that writes output of its own, such as a report, a published site, a downloaded export or an editor profile, SHALL write it by default under `.try/` in the checkout, a folder Git ignores. A task SHALL leave `target/` to Cargo, because `target/` can be a link to a build cache outside the checkout, where a write that an agent starts asks a person for approval. A task that produces release archives MAY keep Cargo's `target/distrib` default when it accepts another output directory.

#### Scenario: Parity output stays in the worktree

- **WHEN** an agent runs a parity task in a worktree whose `target/` links outside it
- **THEN** the task writes its run under `.try/parity/`, and the agent can read the report without a permission prompt

#### Scenario: Cargo output unchanged

- **WHEN** a task builds `lsg`
- **THEN** the build is still at `target/release/lsg`

## MODIFIED Requirements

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
