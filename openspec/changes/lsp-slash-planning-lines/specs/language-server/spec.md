## ADDED Requirements

### Requirement: Answer completion of a slash command that writes a planning line

After a `/`, the server SHALL offer `Deadline` and `Scheduled` after the task markers, in Logseq 0.10.15's order, when it knows the local date. A chosen command SHALL replace the typed command with nothing and write `DEADLINE: <…>` or `SCHEDULED: <…>` with today's date as `yyyy-MM-dd EEE` in place of the block's own line with that keyword, or after the block's first line, two spaces past the bullet. The item's `detail` SHALL be that line. The commands SHALL be left out on a block whose first line has no text.

#### Scenario: A new scheduled line

- **WHEN** a client applies the item `Scheduled` with its additional edits in `- buy pears /sched` on 2026-12-04
- **THEN** the item's `detail` is `SCHEDULED: <2026-12-04 Fri>`, and the buffer reads `- buy pears ` and then `  SCHEDULED: <2026-12-04 Fri>`

#### Scenario: The block's own deadline

- **WHEN** a client applies the item `Deadline` in `- buy pears /dead` followed by `  DEADLINE: <2020-01-01 Wed>`
- **THEN** the block holds one `DEADLINE:` line, with today's date

#### Scenario: A nested block

- **WHEN** a client applies the item `Scheduled` in `- pears /sched` above a nested block that has its own `SCHEDULED:` line
- **THEN** the new line goes after `- pears`, and the nested block's line stays as it was

#### Scenario: An empty block

- **WHEN** a buffer holds `- /sched` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no item `Scheduled`
