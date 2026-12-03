## ADDED Requirements

### Requirement: Read the task settings

The garden settings SHALL read `:preferred-workflow` from `logseq/config.edn` as Logseq does: a name that holds `now` or `NOW` and a missing key are the workflow that starts with `LATER`, and any other name is the workflow that starts with `TODO`. The settings SHALL read time tracking as on unless `:feature/enable-timetracking?` is `false`.

#### Scenario: A garden without the keys

- **WHEN** `logseq/config.edn` sets neither key
- **THEN** the workflow starts with `LATER` and time tracking is on

#### Scenario: A garden that sets both keys

- **WHEN** `logseq/config.edn` holds `:preferred-workflow :todo` and `:feature/enable-timetracking? false`
- **THEN** the workflow starts with `TODO` and time tracking is off

### Requirement: Plan a block's next task state

For an offset in a block, the index SHALL plan one replacement in the block's first line that writes the marker after the one the block has: `TODO` to `DOING`, `LATER` to `NOW`, `DOING` and `NOW` to `DONE`, and `DONE` to no marker. A block without a marker, and one with another of Logseq's marker words, SHALL get the first marker of the garden's workflow. The plan SHALL follow an open buffer's text.

#### Scenario: The cycle that starts with TODO

- **WHEN** the workflow starts with `TODO`, time tracking is off and the plan is applied four times to `- Pear tart`, from an offset in its property line
- **THEN** the line reads `- TODO Pear tart`, `- DOING Pear tart`, `- DONE Pear tart` and `- Pear tart`

#### Scenario: The cycle that starts with LATER

- **WHEN** the workflow starts with `LATER` and time tracking is off
- **THEN** `- Pear tart` gets `LATER`, `- LATER Pear tart` gets `NOW` and `- NOW Pear tart` gets `DONE`

#### Scenario: A marker outside the cycle

- **WHEN** the workflow starts with `TODO` and the block reads `- WAITING`
- **THEN** the plan replaces `WAITING` with `TODO`

### Requirement: Where the task marker goes

A marker SHALL be one of Logseq's marker words at the start of the first line's text, followed by white space or the end of the line. The replacement SHALL cover the marker and one white space after it, and a new marker SHALL be followed by one space when text follows it. In a heading block the marker SHALL go after the `#` marks.

#### Scenario: A heading block

- **WHEN** the block reads `- ## 🍎 Café plans` and the workflow starts with `TODO`
- **THEN** the plan inserts `TODO ` before `🍎`

#### Scenario: A word that starts with a marker

- **WHEN** the block reads `- TODOs for the week`
- **THEN** the block has no marker

### Requirement: Positions without a next task state

The index SHALL refuse, with the reason, an offset before the first block, a block whose first line is empty, is a property, or opens a code block, a quote, a table or an Org block, and, while time tracking is on, the steps where Logseq writes a `CLOCK:` line: `TODO` to `DOING`, `LATER` to `NOW`, and `DOING` or `NOW` to `DONE`.

#### Scenario: A garden that tracks time

- **WHEN** time tracking is on and the workflow starts with `TODO`
- **THEN** `- Pear tart` gets `TODO`, `- TODO Pear tart` is refused with a reason that names `:feature/enable-timetracking? false`, and `- DONE Pear tart` loses its marker

#### Scenario: Blocks without text to mark

- **WHEN** the offset is in the page properties, in an empty bullet, in a block that opens with a code block or in a block that opens with a quote
- **THEN** each plan is refused
