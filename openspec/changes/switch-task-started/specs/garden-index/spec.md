## ADDED Requirements

### Requirement: Plan a click on a task's marker switch

For an offset in a block, the index SHALL plan what a click on the block's marker switch writes in Logseq 0.10.15, whose `marker-switch` in [`src/main/frontend/components/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1861-L1877) defines it. A `TODO` block SHALL get `DOING`, a `DOING` block `TODO`, a `LATER` block `NOW` and a `NOW` block `LATER`, whichever workflow the garden uses. The marker SHALL be replaced where the next task state replaces it. While time tracking is on, the steps to `DOING` and `NOW` SHALL open a `CLOCK:` line and the steps to `TODO` and `LATER` SHALL close the block's open one, as Logseq's [`with-marker-time`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256-L284) does. The index SHALL refuse, with the reason, a block with any other marker or none, which has no switch in Logseq, and the positions the next task state refuses.

#### Scenario: Start a TODO and put it back

- **WHEN** time tracking is off and the plan is applied twice to `- TODO Pear tart`
- **THEN** the line reads `- DOING Pear tart` and then `- TODO Pear tart`

#### Scenario: LATER and NOW in a garden that starts with TODO

- **WHEN** the workflow starts with `TODO` and the block reads `- NOW Pear tart`
- **THEN** the plan writes `LATER`

#### Scenario: Put a started task back

- **WHEN** time tracking is on and the block reads `- DOING Pear tart` with an open `CLOCK:` line in its logbook
- **THEN** the plan writes `TODO` and closes the clock line

#### Scenario: Blocks without a switch

- **WHEN** the block reads `- Ideas`, `- DONE Pie`, `- WAITING Cake` or `- CANCELED Tea`
- **THEN** the plan is refused with a reason that names `TODO`, `DOING`, `LATER` and `NOW`

### Requirement: Plan a click on the marker switches of a range

For a range, the index SHALL take the blocks that the next task states of a range take, and plan a switch click for each block that has a switch. When any of them is `DOING` or `NOW`, the plan SHALL hold a step for each of those blocks only, each writing `TODO` or `LATER`; otherwise it SHALL hold a step for each `TODO` and `LATER` block. Logseq has no switch for a selection, so the range follows the rule of a click on the checkboxes of a range: settle the started tasks first. The plan's title SHALL be the step's title for one step, and `Mark <count> blocks as <marker>` for more, naming the first step's marker. A range without a switch SHALL be refused.

#### Scenario: A range with started and waiting tasks

- **WHEN** the range holds `- TODO Plan`, `- DOING Sow`, `- DONE Rest` and `- NOW Reap`
- **THEN** the plan holds two steps, `TODO` on `Sow` and `LATER` on `Reap`, and its title is `Mark 2 blocks as TODO`

#### Scenario: A range with no started task

- **WHEN** the range holds `- TODO Plan` and `- LATER Reap`
- **THEN** `Plan` gets `DOING` and `Reap` gets `NOW`

#### Scenario: A range without a switch

- **WHEN** the range holds only `- DONE Pie` and `- Ideas`
- **THEN** the plan is refused

#### Scenario: Pages that the plan does not decide

- **WHEN** a person reads this requirement for the page cases of `.rulesync/rules/logseq-parity.md`
- **THEN** none applies: the plan rewrites a marker in a block of an open page and decides no page that `lsg` knows, offers, shows or publishes
