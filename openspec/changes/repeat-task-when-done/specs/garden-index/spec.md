## ADDED Requirements

### Requirement: Move a repeating task forward when its checkbox is clicked

When a click on a block's checkbox would write `DONE` and the block's own `SCHEDULED:` or `DEADLINE:` date has a repeater, the index SHALL plan what Logseq 0.10.15's [`check`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L708-L718) and [`update-timestamps-content!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L676-L706) write in place of `DONE`. A repeating date is `<yyyy-MM-dd>`, optionally its weekday and a time `HH:MM`, and a repeater: `+`, `.+` or `++`, a count of one or more, and `h`, `d`, `w`, `m` or `y`. The index SHALL read the first `SCHEDULED:` and the first `DEADLINE:` line among the block's own lines, and SHALL plan:

- each repeating date replaced with its next date, as [`next-timestamp-text`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repeated.cljs#L84-L108) gives it: `+` adds one step; `.+` adds steps until the date is after the time the caller gives; `++` keeps a date after that time and otherwise adds one step. A month step SHALL keep the day of the month, or take the month's last day when it is shorter. The date SHALL be written as `yyyy-MM-dd EEE`, then the time when it has one, then the repeater;
- `TODO` for `DOING` and `LATER` for `NOW`, with every other marker kept;
- the block's open `CLOCK:` line closed, as the step from `DOING` to `DONE` closes it, whether or not time tracking is on;
- the line `* State "DONE" from "<marker>" [<time>]` added to the block's logbook where the time-tracking requirement adds a `CLOCK:` line, with the marker the block had and the time written as `2026-12-28 Mon 10:30`.

The step's title SHALL read `Mark as DONE and repeat on <date>`, with the date and weekday of the first repeating date, as it reads after the edit. A block whose dates have no repeater, or whose brackets hold other text, SHALL get `DONE` as before. A click on a `DONE` block, `lsg.cycleTask` and the `/done` command SHALL leave the date as it is, as Logseq's `uncheck`, `cycle-todo!` and `/DONE` do.

#### Scenario: A daily task done late

- **WHEN** at 10:30 on 2026-12-28 the checkbox of `- TODO Water plants` with `SCHEDULED: <2026-12-04 Fri .+1d>` is clicked
- **THEN** the block reads `- TODO Water plants`, the date reads `<2026-12-29 Tue .+1d>`, the logbook holds `* State "DONE" from "TODO" [2026-12-28 Mon 10:30]`, and the title is `Mark as DONE and repeat on 2026-12-29 Tue`

#### Scenario: A started task with both dates

- **WHEN** at 10:30 on 2026-12-28 the checkbox of `- DOING Review` is clicked, with `SCHEDULED: <2026-12-21 Mon 09:00 +1w>`, `DEADLINE: <2026-12-25 Fri ++1w>` and an open `CLOCK:` line from 10:00
- **THEN** the block reads `- TODO Review`, the dates read `<2026-12-28 Mon 09:00 +1w>` and `<2027-01-01 Fri ++1w>`, the clock line closes with `00:30:00`, and the logbook ends with `* State "DONE" from "DOING" [2026-12-28 Mon 10:30]`

#### Scenario: A monthly date on the last day

- **WHEN** a task with `SCHEDULED: <2026-01-31 Sat +1m>` is checked
- **THEN** the date reads `<2026-02-28 Sat +1m>`

#### Scenario: A date that does not repeat

- **WHEN** the checkbox of `- TODO Pie` with `SCHEDULED: <2026-12-04 Fri>` is clicked, or a child block holds the repeating date
- **THEN** the plan writes `DONE`

#### Scenario: Pages that the plan does not decide

- **WHEN** a person reads this requirement for the page cases of `.rulesync/rules/logseq-parity.md`
- **THEN** none applies: the plan rewrites a task's marker, dates and logbook in an open page and decides no page that `lsg` knows, offers, shows or publishes

## MODIFIED Requirements

### Requirement: Plan a click on a task's checkbox

For an offset in a block, the index SHALL plan what a click on the block's checkbox writes in Logseq 0.10.15, whose `check` and `uncheck` functions in [`src/main/frontend/handler/editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L708-L731) and `block-checkbox` in [`src/main/frontend/components/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1829-L1848) define it. A block whose marker is `TODO`, `LATER`, `DOING`, `NOW`, `IN-PROGRESS`, `WAIT` or `WAITING` SHALL get `DONE`, unless its date repeats, as the requirement "Move a repeating task forward when its checkbox is clicked" says. A `DONE` block SHALL get the first marker of the garden's workflow, `LATER` or `TODO`. The marker SHALL be replaced where the next task state replaces it. While time tracking is on, the step from `DOING` or `NOW` to `DONE` SHALL also close the block's open `CLOCK:` line, and no other step SHALL write a clock line. The index SHALL refuse, with the reason, a block without a marker and a `CANCELED` or `CANCELLED` block, which have no checkbox in Logseq, and the positions the next task state refuses.

#### Scenario: Check and uncheck a TODO

- **WHEN** the workflow starts with `TODO`, time tracking is off and the plan is applied twice to `- TODO Pear tart`
- **THEN** the line reads `- DONE Pear tart` and then `- TODO Pear tart`

#### Scenario: Every open marker

- **WHEN** the block's marker is `TODO`, `LATER`, `DOING`, `NOW`, `IN-PROGRESS`, `WAIT` or `WAITING`
- **THEN** the plan writes `DONE`

#### Scenario: A DONE task in a garden that starts with LATER

- **WHEN** the workflow starts with `LATER` and the block reads `- DONE Pear tart`
- **THEN** the plan writes `LATER`

#### Scenario: A started task

- **WHEN** time tracking is on and the block reads `- DOING Pear tart` with an open `CLOCK:` line in its logbook
- **THEN** the plan writes `DONE` and closes the clock line

#### Scenario: Blocks without a checkbox

- **WHEN** the block reads `- Ideas`, `- CANCELED Pie` or `- CANCELLED Cake`
- **THEN** the plan is refused with a reason that says the block is no task with a checkbox

### Requirement: Plan a click on the checkboxes of a range

For a range, the index SHALL take the blocks that the next task states of a range take, and plan a checkbox click for each block that has a checkbox. When any of them is open, the plan SHALL hold a step for each open block only, each writing `DONE` or, for a repeating task, moving it forward; otherwise it SHALL hold a step for each `DONE` block. Logseq has no checkbox for a selection, so the range follows the common rule of a checklist: mark the unfinished tasks done, and open the tasks again only when all are done. The plan's title SHALL be the step's title for one step, and `Mark <count> blocks as <marker>` for more, where a repeating task's step counts as `DONE`. A range without a checkbox SHALL be refused.

#### Scenario: A range with open and finished tasks

- **WHEN** the workflow starts with `TODO` and the range holds `- TODO Plan`, `- DONE Sow`, `- Rest` and `- LATER Reap`
- **THEN** the plan holds two steps that write `DONE` on `Plan` and `Reap`, and its title is `Mark 2 blocks as DONE`

#### Scenario: A range of finished tasks

- **WHEN** the workflow starts with `TODO` and every task of the range is `DONE`
- **THEN** each task gets `TODO`

#### Scenario: A range without a checkbox

- **WHEN** the range holds only `- CANCELED Pie` and `- Ideas`
- **THEN** the plan is refused

#### Scenario: A range with a repeating task

- **WHEN** the workflow starts with `TODO` and the range holds `- TODO Sow` with `DEADLINE: <2026-12-04 Fri +1w>`, and `- TODO Reap`
- **THEN** the plan moves `Sow` forward, writes `DONE` on `Reap`, and its title is `Mark 2 blocks as DONE`
