## ADDED Requirements

### Requirement: Plan the next task states of a range

For a range of one document, the index SHALL plan a block's next task state for each block that has a line of its own between the first and the last line of the range, in the order of the document. A block's own lines SHALL end before its first nested block. A range that ends at the start of a line SHALL end on the line before. The plan's title SHALL be the step's title for one step, and `Move <count> blocks to their next task state` for more.

#### Scenario: Blocks with different markers

- **WHEN** the workflow starts with `TODO`, time tracking is off and the range runs from the line of `- TODO Plan` over its nested blocks `- DOING Sow`, `- DONE Reap` and `- Rest` to the start of the next line
- **THEN** the plan holds four steps that write `DOING`, `DONE`, no marker and `TODO`, and its title is `Move 4 blocks to their next task state`

#### Scenario: A range inside a property line

- **WHEN** the range starts and ends in the property line of `- Pear tart`, which has nested blocks
- **THEN** the plan holds one step, for `- Pear tart`

#### Scenario: A range over nested blocks alone

- **WHEN** the range covers the lines of two nested blocks and no line of their parent
- **THEN** the plan holds a step for each nested block and none for the parent

### Requirement: Blocks a range leaves as they are

The plan of a range SHALL leave out a block that the index refuses a position in, and SHALL count the blocks it leaves out because Logseq writes a `CLOCK:` line with their step. The index SHALL refuse a range in which no block changes: with the clock reason when it left a block out for that reason, and otherwise because no block in the range holds text to mark.

#### Scenario: An empty bullet among tasks

- **WHEN** the range covers `- DOING Sow`, an empty bullet and `- DONE Reap` and time tracking is off
- **THEN** the plan holds two steps and counts no block

#### Scenario: A garden that tracks time

- **WHEN** time tracking is on and the range covers `- TODO Sow`, `- DONE Reap` and `- Ideas`
- **THEN** the plan holds the steps for `- DONE Reap` and `- Ideas` and counts one block

#### Scenario: A range without a block that changes

- **WHEN** the range covers the page properties alone, or covers `- TODO Sow` alone while time tracking is on
- **THEN** the index refuses each range, the second with a reason that names `:feature/enable-timetracking? false`
