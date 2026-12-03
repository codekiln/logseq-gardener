## MODIFIED Requirements

### Requirement: Read the task settings

The garden settings SHALL read `:preferred-workflow` from `logseq/config.edn` as Logseq does: a name that holds `now` or `NOW` and a missing key are the workflow that starts with `LATER`, and any other name is the workflow that starts with `TODO`. The settings SHALL read time tracking as on unless `:feature/enable-timetracking?` is `false`, and SHALL read clock lines as writing seconds unless `:logbook/settings` sets `:with-second-support?` to `false` or `nil`.

#### Scenario: A garden without the keys

- **WHEN** `logseq/config.edn` sets neither key
- **THEN** the workflow starts with `LATER`, time tracking is on and clock lines write seconds

#### Scenario: A garden that sets both keys

- **WHEN** `logseq/config.edn` holds `:preferred-workflow :todo` and `:feature/enable-timetracking? false`
- **THEN** the workflow starts with `TODO` and time tracking is off

#### Scenario: A garden that writes minutes

- **WHEN** `logseq/config.edn` holds `:logbook/settings {:with-second-support? false}`
- **THEN** clock lines write no seconds

### Requirement: Plan a block's next task state

For an offset in a block, the index SHALL plan one replacement in the block's first line that writes the marker after the one the block has: `TODO` to `DOING`, `LATER` to `NOW`, `DOING` and `NOW` to `DONE`, and `DONE` to no marker. A block without a marker, and one with another of Logseq's marker words, SHALL get the first marker of the garden's workflow. While time tracking is on, the plan SHALL also hold the block's logbook edit after the marker's replacement. The plan SHALL follow an open buffer's text.

#### Scenario: The cycle that starts with TODO

- **WHEN** the workflow starts with `TODO`, time tracking is off and the plan is applied four times to `- Pear tart`, from an offset in its property line
- **THEN** the line reads `- TODO Pear tart`, `- DOING Pear tart`, `- DONE Pear tart` and `- Pear tart`

#### Scenario: The cycle that starts with LATER

- **WHEN** the workflow starts with `LATER` and time tracking is off
- **THEN** `- Pear tart` gets `LATER`, `- LATER Pear tart` gets `NOW` and `- NOW Pear tart` gets `DONE`

#### Scenario: A marker outside the cycle

- **WHEN** the workflow starts with `TODO` and the block reads `- WAITING`
- **THEN** the plan replaces `WAITING` with `TODO`

### Requirement: Positions without a next task state

The index SHALL refuse, with the reason, an offset before the first block, and a block whose first line is empty, is a property, or opens a code block, a quote, a table or an Org block.

#### Scenario: A garden that tracks time

- **WHEN** time tracking is on and the workflow starts with `TODO`
- **THEN** `- Pear tart` gets `TODO`, `- TODO Pear tart` gets `DOING` and `- DONE Pear tart` loses its marker

#### Scenario: Blocks without text to mark

- **WHEN** the offset is in the page properties, in an empty bullet, in a block that opens with a code block or in a block that opens with a quote
- **THEN** each plan is refused

### Requirement: Blocks a range leaves as they are

The plan of a range SHALL leave out a block that the index refuses a position in. The index SHALL refuse a range in which no block changes, because no block in the range holds text to mark.

#### Scenario: An empty bullet among tasks

- **WHEN** the range covers `- DOING Sow`, an empty bullet and `- DONE Reap` and time tracking is off
- **THEN** the plan holds two steps

#### Scenario: A garden that tracks time

- **WHEN** time tracking is on and the range covers `- TODO Sow`, `- DONE Reap` and `- Ideas`
- **THEN** the plan holds three steps, and the step for `- TODO Sow` writes a logbook

#### Scenario: A range without a block that changes

- **WHEN** the range covers the page properties alone
- **THEN** the index refuses the range with a reason that says no block in the range holds text to mark

## ADDED Requirements

### Requirement: Write a task's logbook while the garden tracks time

While time tracking is on, the step from `TODO` to `DOING` or from `LATER` to `NOW` SHALL add `CLOCK: [<time>]` to the block's `:LOGBOOK:` drawer: before the drawer's `:END:` line when the block's own lines hold the drawer, and otherwise as a new drawer after the block's first line and the property, `SCHEDULED:` and `DEADLINE:` lines that follow it, indented two spaces past the bullet. The step from `DOING` or `NOW` to `DONE` SHALL replace the drawer's last line, when it reads `CLOCK: [<start>]`, with `CLOCK: [<start>]--[<time>] =>  <duration>`. The time SHALL be the time the caller gives, written as `2026-12-03 Thu 15:20:11`, and the duration `HH:MM:SS`; without seconds they SHALL be `2026-12-03 Thu 15:20` and `HH:MM`.

#### Scenario: A task that starts

- **WHEN** at 15:20:11 on 2026-12-03, `- TODO Sow` with the property `id:: 1` and a `SCHEDULED:` line moves to `DOING`, and `- LATER Reap` with a logbook that holds a closed line moves to `NOW`
- **THEN** `- DOING Sow` gets a drawer after the `SCHEDULED:` line that holds `CLOCK: [2026-12-03 Thu 15:20:11]`, and the logbook of `- NOW Reap` gets that line before its `:END:`

#### Scenario: A task that ends

- **WHEN** a task whose logbook ends with `CLOCK: [2026-12-02 Wed 23:50:00]` moves to `DONE` at 01:15:09 on 2026-12-03
- **THEN** that line reads `CLOCK: [2026-12-02 Wed 23:50:00]--[2026-12-03 Thu 01:15:09] =>  01:25:09`

#### Scenario: A task that ends without an open line

- **WHEN** a task with no logbook, or a logbook whose last line is closed, moves to `DONE`
- **THEN** the plan changes the marker alone
