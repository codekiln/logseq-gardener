## ADDED Requirements

### Requirement: Plan a click on a task's checkbox

For an offset in a block, the index SHALL plan what a click on the block's checkbox writes in Logseq 0.10.15, whose `check` and `uncheck` functions in [`src/main/frontend/handler/editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L708-L731) and `block-checkbox` in [`src/main/frontend/components/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1829-L1848) define it. A block whose marker is `TODO`, `LATER`, `DOING`, `NOW`, `IN-PROGRESS`, `WAIT` or `WAITING` SHALL get `DONE`. A `DONE` block SHALL get the first marker of the garden's workflow, `LATER` or `TODO`. The marker SHALL be replaced where the next task state replaces it. While time tracking is on, the step from `DOING` or `NOW` to `DONE` SHALL also close the block's open `CLOCK:` line, and no other step SHALL write a clock line. The index SHALL refuse, with the reason, a block without a marker and a `CANCELED` or `CANCELLED` block, which have no checkbox in Logseq, and the positions the next task state refuses.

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

For a range, the index SHALL take the blocks that the next task states of a range take, and plan a checkbox click for each block that has a checkbox. When any of them is open, the plan SHALL hold a step for each open block only, each writing `DONE`; otherwise it SHALL hold a step for each `DONE` block. Logseq has no checkbox for a selection, so the range follows the common rule of a checklist: mark the unfinished tasks done, and open the tasks again only when all are done. The plan's title SHALL be the step's title for one step, and `Mark <count> blocks as <marker>` for more. A range without a checkbox SHALL be refused.

#### Scenario: A range with open and finished tasks

- **WHEN** the workflow starts with `TODO` and the range holds `- TODO Plan`, `- DONE Sow`, `- Rest` and `- LATER Reap`
- **THEN** the plan holds two steps that write `DONE` on `Plan` and `Reap`, and its title is `Mark 2 blocks as DONE`

#### Scenario: A range of finished tasks

- **WHEN** the workflow starts with `TODO` and every task of the range is `DONE`
- **THEN** each task gets `TODO`

#### Scenario: A range without a checkbox

- **WHEN** the range holds only `- CANCELED Pie` and `- Ideas`
- **THEN** the plan is refused
