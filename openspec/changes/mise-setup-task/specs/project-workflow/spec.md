## ADDED Requirements

### Requirement: One command sets up a checkout

`mise run setup` SHALL install the pinned tools, install the lefthook Git hooks, generate the AI configuration from `.rulesync/` and fetch the locked Rust dependencies, in that order, and SHALL be safe to run again. `README.md`, `CONTRIBUTING.md` and the generated agent instructions SHALL say "First-time setup: `mise run setup`".

#### Scenario: A new worktree
- **WHEN** a contributor creates a worktree and runs `mise run setup`
- **THEN** the hooks are installed, the generated AI configuration matches `.rulesync/`, and `mise run ci` needs no further setup step

#### Scenario: Run again
- **WHEN** `mise run setup` runs in a checkout it has already set up
- **THEN** it finishes without error and changes no tracked file
