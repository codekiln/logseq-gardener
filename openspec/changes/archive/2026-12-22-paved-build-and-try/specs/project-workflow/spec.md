## ADDED Requirements

### Requirement: One command builds and tries a checkout in LazyVim

The repository SHALL provide `mise run nvim:try`, which builds the checkout's `lsg`, copies a Logseq garden into `.try/gardens/` inside the checkout, and starts Neovim there with LazyVim, the checkout's Neovim plugin and the checkout's `target/release` first on PATH. It SHALL keep mise on its own data, cache, state and config folders while LazyVim's `XDG_*` folders point at the profile. It SHALL leave the build in `target/release` and write nothing outside the checkout except through Git's shared clone, Cargo and Neovim's profile in `target/`. With `--lua <file>` it SHALL run the Lua file headless on the page and exit with its result.

#### Scenario: Try a change on a garden

- **WHEN** an agent runs `mise run nvim:try --garden <garden> --lua <file> <page>` in a worktree
- **THEN** `lsg lsp` attaches to the page from the worktree's `target/release/lsg`, the plugin loads from the worktree, and the garden copy is under `.try/gardens/`

#### Scenario: The build was deleted

- **WHEN** `target/release/lsg` is missing and an agent runs `mise run nvim:try`
- **THEN** the task builds `lsg` before it starts Neovim

### Requirement: A diagnostic lists the ways to build and try

The repository SHALL provide `mise run try:doctor`, which prints the paved commands, what runs with no person and what stops at a person, and the newest lessons from `.paved/build-and-try/lessons.md`. It SHALL exit 1 with the command that fixes the problem when the checkout has no build or the build is older than the source, and exit 0 otherwise.

#### Scenario: No build yet

- **WHEN** a checkout has no `target/release/lsg` and an agent runs `mise run try:doctor`
- **THEN** it prints `mise run build:release` as the fix and exits 1

#### Scenario: Ready to try

- **WHEN** the build is newer than the source
- **THEN** the doctor exits 0 and prints the commands, the guards and the newest lessons

### Requirement: The build-and-try layer records guidance and lessons

The repository SHALL keep `.paved/build-and-try/` under version control, with `README.md` listing the commands, `guards.md` saying what stops at a person and why, and `lessons.md` holding dated lessons, newest first, each with a symptom, a cause, the paved way and a link. The agent instructions SHALL name `mise run nvim:try` and `mise run try:doctor`, and say to add a lesson when a try surprises the agent.

#### Scenario: An agent learns something new

- **WHEN** an agent's try meets a problem the lessons do not cover
- **THEN** the agent instructions direct it to add an entry at the top of `lessons.md` in the pull request it is on
