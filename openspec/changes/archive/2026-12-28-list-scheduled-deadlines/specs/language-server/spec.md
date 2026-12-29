## ADDED Requirements

### Requirement: List the blocks scheduled or due in the coming days

The `initialize` response SHALL list `lsg.scheduledDeadlines` in `executeCommandProvider.commands`. The command SHALL take no argument, or an object whose `date` is a `yyyy-MM-dd` day, and SHALL answer with the index's list for that day, or for the server's local date without one. Each item SHALL hold the `uri` of the block's file, the `range` of the block's first line from its bullet to the line's end, and a `text` made of the first line after the bullet and each planning date as written, separated by two spaces. The server SHALL read the text of open buffers before it is saved. An argument that is not an object, and a `date` that is not a `yyyy-MM-dd` day, SHALL get an error.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.scheduledDeadlines`

#### Scenario: A task due this week

- **WHEN** a client runs `lsg.scheduledDeadlines` with `{"date": "2026-12-28"}` and `pages/Kitchen.md` holds `- TODO Pay rent` with `DEADLINE: <2026-12-30 Wed>` on the next line
- **THEN** the answer holds one item with the URI of `pages/Kitchen.md`, the range of line 0, and the text `TODO Pay rent  DEADLINE: <2026-12-30 Wed>`

#### Scenario: An unsaved buffer

- **WHEN** a client opens a buffer, types a task scheduled tomorrow without saving, and runs the command
- **THEN** the answer holds the task

#### Scenario: A date that is not a day

- **WHEN** a client runs the command with `{"date": "soon"}`
- **THEN** the server answers with an error
