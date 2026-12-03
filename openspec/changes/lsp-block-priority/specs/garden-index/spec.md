## ADDED Requirements

### Requirement: Plan a block's priority

For an offset in a block and a priority `A`, `B` or `C`, the index SHALL plan one replacement in the block's first line that writes `[#A]`, `[#B]` or `[#C]` after the `#` marks of a heading block and after a task marker and the white space after it. An `[#A]`, `[#B]` or `[#C]` there, with one white space after it, SHALL be replaced; otherwise the priority and a space SHALL be inserted. A marker at the end of the line SHALL get a space and the priority after it. The plan SHALL refuse a block that already has the priority, and the blocks `lsg.cycleTask` refuses.

#### Scenario: A task block without a priority

- **WHEN** the plan for `A` is applied to `- ## TODO Pear tart`
- **THEN** the line reads `- ## TODO [#A] Pear tart`

#### Scenario: A block with another priority

- **WHEN** the plan for `C` is applied to `- [#A] Pear tart`
- **THEN** the line reads `- [#C] Pear tart`

#### Scenario: A block that has the priority

- **WHEN** the index plans `B` for `- DOING [#B] Pear tart`
- **THEN** the plan is refused because the block has that priority

### Requirement: Plan the priority of every block of a range

For a range and a priority, the index SHALL plan one replacement for every block that has a line of its own between the range's first and last line, as for the next task state of a range, and SHALL leave out the blocks the plan for one block refuses. A range in which no block changes SHALL be refused.

#### Scenario: Three blocks

- **WHEN** the index plans `A` for a range over `- Ideas`, `- [#A] Jam` and `- TODO [#B] Tart`
- **THEN** the plan writes `- [#A] Ideas` and `- TODO [#A] Tart` and leaves `- [#A] Jam` as it is
