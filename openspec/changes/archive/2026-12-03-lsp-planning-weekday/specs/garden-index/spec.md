## ADDED Requirements

### Requirement: A planning date with another weekday is a problem

The problems of a document SHALL include a warning with the code `wrong-weekday` for each planning date whose weekday names another day than its date. A planning date SHALL be the `<…>` after `SCHEDULED: ` or `DEADLINE: ` at the start of a line that does not start with `- `, outside a fenced code block, including one whose opening fence follows a bullet's `- `, holding a `yyyy-MM-dd` date and a weekday made of letters. A weekday that differs from the date's own only in case SHALL be no problem. The problem's range SHALL be the weekday, and its message SHALL name the date, the date's weekday and the written weekday.

#### Scenario: A weekday that names another day

- **WHEN** a page holds `- TODO Sow` and `  SCHEDULED: <2026-12-04 Mon 10:00>`
- **THEN** its problems hold one warning `wrong-weekday` on `Mon` with the message `2026-12-04 is a Fri, and the text says Mon`

#### Scenario: Dates that are no problem

- **WHEN** a page holds `  DEADLINE: <2026-12-05 Sat>`, `  SCHEDULED: <2026-12-04 fri>`, `  SCHEDULED: <2026-12-04>`, `- SCHEDULED: <2026-12-04 Mon>`, or `  SCHEDULED: <2026-12-04 Mon>` inside a fenced code block that opens on the line `- ```
- **THEN** none of them is a problem
