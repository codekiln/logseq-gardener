## ADDED Requirements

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
