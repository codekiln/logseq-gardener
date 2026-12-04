## ADDED Requirements

### Requirement: Planning dates in a journal's references

The references of a journal, with a file or without one, SHALL include each planning date whose `yyyy-MM-dd` date is the journal's day, as the requirement "The journal of a planning date" reads planning dates, whatever the task's state. Each range SHALL run from `<` through `>`. The list SHALL stay in path and then source order. A page that is no journal SHALL get no planning dates.

#### Scenario: A journal with a file

- **WHEN** `journals/2026_12_04.md` exists and a page holds `  SCHEDULED: <2026-12-04 Fri 10:00 .+1d>` under a TODO task, `  DEADLINE: <2026-12-04 Fri>` under a DONE task, `  SCHEDULED: <2026-12-05 Sat>`, and `SCHEDULED: <2026-12-04 Fri>` inside a fenced code block
- **THEN** the references of the journal are `<2026-12-04 Fri 10:00 .+1d>` and `<2026-12-04 Fri>`

#### Scenario: A journal without a file

- **WHEN** no file answers to `Dec 5th, 2026` and the garden holds `[[Dec 5th, 2026]]` and `  SCHEDULED: <2026-12-05 Sat>`
- **THEN** the references of `Dec 5th, 2026` are both, in source order
