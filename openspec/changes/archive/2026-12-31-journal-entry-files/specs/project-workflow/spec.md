## ADDED Requirements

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
