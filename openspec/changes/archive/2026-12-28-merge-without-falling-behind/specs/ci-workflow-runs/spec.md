## ADDED Requirements

### Requirement: Report a failed ci run on main as one issue

The `Main health` workflow SHALL run each time the CI workflow completes for a push to `main`, and SHALL act only when the run's commit is still `main`'s newest commit. When that run failed, the workflow SHALL open an issue labelled `main-broken` that links the run and the commit, or SHALL comment with those links on the open `main-broken` issue when one exists. When that run succeeded, the workflow SHALL close the open `main-broken` issue with a comment that links the run. A cancelled or skipped run SHALL change no issue.

#### Scenario: First failure on main

- **WHEN** CI fails for `main`'s newest commit and no `main-broken` issue is open
- **THEN** `Main health` opens one issue labelled `main-broken` that links the failed run and the commit

#### Scenario: Another failure while the issue is open

- **WHEN** CI fails for `main`'s newest commit and a `main-broken` issue is open
- **THEN** `Main health` comments on that issue with links to the failed run and the commit, and opens no other issue

#### Scenario: Main passes again

- **WHEN** CI passes for `main`'s newest commit and a `main-broken` issue is open
- **THEN** `Main health` closes the issue with a comment that links the passing run

#### Scenario: A run for an older commit finishes late

- **WHEN** CI fails or passes for a commit that is no longer `main`'s newest commit
- **THEN** `Main health` opens, comments on and closes no issue

#### Scenario: Cancelled run

- **WHEN** a CI run for `main`'s newest commit is cancelled
- **THEN** `Main health` opens, comments on and closes no issue
