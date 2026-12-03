## ADDED Requirements

### Requirement: Clock summary of a task

While the garden tracks time, for a range of one document the index SHALL list, in source order, each block whose marker is `TODO`, `LATER` or `DONE` and whose first line ends inside the range, with the offset at the end of that line, the total of the durations after `=>` on the finished `CLOCK:` lines of its `:LOGBOOK:` drawer, and those lines, newest first, at most 10. A duration SHALL read as hours and minutes, or hours, minutes and seconds. The total SHALL read `45s` under a minute, and otherwise as days, hours and minutes with each part that is not zero, such as `1h20m` or `1d1h3m`. A block whose lines add up to no time SHALL be left out.

#### Scenario: A finished task

- **WHEN** a block reads `- DONE Sow` and its logbook holds `CLOCK: [2026-12-02 Wed 10:00:00]--[2026-12-02 Wed 10:30:00] =>  00:30:00` and `CLOCK: [2026-12-03 Thu 08:00]--[2026-12-03 Thu 08:50] =>  00:50`
- **THEN** the list holds `1h20m` at the end of `- DONE Sow`, with the `08:00` line before the `10:00` line

#### Scenario: Under a minute

- **WHEN** a `LATER` block's logbook holds one finished line of `00:00:45` and one open line
- **THEN** the list holds `45s` for it

#### Scenario: A running task

- **WHEN** a `DOING` or `NOW` block's logbook holds a finished line
- **THEN** the list leaves the block out

#### Scenario: A garden that tracks no time

- **WHEN** `logseq/config.edn` sets `:feature/enable-timetracking? false`
- **THEN** the list is empty
