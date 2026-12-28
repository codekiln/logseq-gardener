## ADDED Requirements

### Requirement: List the blocks scheduled or due in the coming days

The index SHALL list, for a day, the blocks that Logseq 0.10.15 shows in the "SCHEDULED AND DEADLINE" list on that day's journal ([`model.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1285-L1318)). A block SHALL be listed when it has a `SCHEDULED: <…>` or `DEADLINE: <…>` date `d` such that `d` is no later than the day plus the garden's future days, and `d` is the day or later or the block is repeated. A block is repeated when any of its planning dates has a repeater: `+`, `++` or `.+`, a number and one of `h`, `d`, `w`, `m` or `y`, with an optional org-habit limit after a `/`, such as `.+2d/3d`. A block keeps one `SCHEDULED:` and one `DEADLINE:` date, the last one written of each, as Logseq does ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L254-L271)). A block whose marker is `DONE`, `CANCELED` or `CANCELLED` SHALL NOT be listed; a block with any other marker, or none, SHALL be. Each listed block SHALL appear once, with its file, the place of its bullet's `-`, its first line's text after the bullet and each of its planning dates as written. Blocks SHALL come in path order and then source order.

The garden's future days SHALL be `:scheduled/future-days` from `logseq/config.edn` when it is an integer, and 7 otherwise ([`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L526-L529)).

#### Scenario: Tasks in the coming week

- **WHEN** the day is 2026-12-28 and pages hold `- TODO Pay rent` with `SCHEDULED: <2026-12-28 Mon>`, `- LATER Call` with `DEADLINE: <2027-01-04 Mon>`, and `- TODO Far` with `SCHEDULED: <2027-01-05 Tue>`
- **THEN** the list holds `TODO Pay rent` and `LATER Call`, and not `TODO Far`

#### Scenario: Finished and past tasks

- **WHEN** the day is 2026-12-28 and pages hold `- DONE Paid` and `- CANCELED Trip` scheduled on 2026-12-29, and `- TODO Late` scheduled on 2026-12-27
- **THEN** the list is empty

#### Scenario: A repeating task whose date has passed

- **WHEN** the day is 2026-12-28 and a page holds `- TODO Water plants` with `SCHEDULED: <2026-12-20 Sun .+1d>`
- **THEN** the list holds `TODO Water plants`

#### Scenario: A block without a marker and a block with both dates

- **WHEN** the day is 2026-12-28 and a page holds `- Dentist` with `SCHEDULED: <2026-12-30 Wed>`, and `- NOW Draft` with both `SCHEDULED: <2026-12-29 Tue>` and `DEADLINE: <2026-12-31 Thu>`
- **THEN** the list holds `Dentist` once and `NOW Draft` once, with both of its dates

#### Scenario: A block with two SCHEDULED lines

- **WHEN** the day is 2026-12-28 and a page holds `- TODO Moved` with `SCHEDULED: <2026-12-29 Tue>` and then `SCHEDULED: <2027-03-01 Mon>`
- **THEN** the list leaves out `TODO Moved`

#### Scenario: A habit's repeater

- **WHEN** the day is 2026-12-28 and a page holds `- TODO Habit` with `SCHEDULED: <2026-12-01 Tue .+2d/3d>`
- **THEN** the list holds `TODO Habit`

#### Scenario: A garden that looks further ahead

- **WHEN** `logseq/config.edn` sets `:scheduled/future-days 14` and a task is scheduled 10 days after the day
- **THEN** the list holds the task

#### Scenario: A date inside a code block

- **WHEN** a fenced code block holds `SCHEDULED: <2026-12-29 Tue>`
- **THEN** the list leaves the code out
