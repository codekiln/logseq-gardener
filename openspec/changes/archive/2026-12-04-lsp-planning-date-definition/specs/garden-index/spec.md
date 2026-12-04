## ADDED Requirements

### Requirement: The journal of a planning date

For an offset of a document, the index SHALL give the planning date there and the journal of its date, as the requirement "Where a date's journal is" gives it. A planning date SHALL be the `<…>` after `SCHEDULED: ` or `DEADLINE: ` at the start of a line that does not start with `- `, outside a fenced code block, whose text starts with a `yyyy-MM-dd` date. The offset SHALL count when it is from `<` through `>` or just after `>`. Its range SHALL run from `<` through `>`.

#### Scenario: A date with a time and a repeater

- **WHEN** a page holds `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>` and the offset is at `<`, inside the date, at `>` or just after it
- **THEN** the index gives the range `<2026-12-04 Fri 10:00 .+1w>` and the journal of 2026-12-04

#### Scenario: No planning date

- **WHEN** the offset is before `<`, in `<soon>` after `DEADLINE: `, or in the block's first line
- **THEN** the index gives nothing
