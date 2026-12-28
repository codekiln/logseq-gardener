## ADDED Requirements

### Requirement: List the NOW and NEXT tasks

The `initialize` response SHALL list `lsg.nowAndNext` in `executeCommandProvider.commands`. The command SHALL take no argument, or an object whose `date` is a `yyyy-MM-dd` day, and SHALL answer with the index's NOW list and then its NEXT list for that day, or for the server's local date without one. Each item SHALL hold the `uri` of the block's file, the `range` of the block's first line from its bullet to the line's end, and a `text` made of the list's name, `NOW` or `NEXT`, a colon, a space and the first line after the bullet. The server SHALL read the text of open buffers before it is saved. An argument that is not an object, and a `date` that is not a `yyyy-MM-dd` day, SHALL get an error.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.nowAndNext`

#### Scenario: A task in progress and a task for tomorrow

- **WHEN** a client runs `lsg.nowAndNext` with `{"date": "2026-12-28"}`, `journals/2026_12_28.md` holds `- NOW Draft`, and `journals/2026_12_29.md` holds `- TODO Buy milk`
- **THEN** the answer holds an item with the URI of `journals/2026_12_28.md`, the range of line 0 and the text `NOW: NOW Draft`, and then an item with the URI of `journals/2026_12_29.md` and the text `NEXT: TODO Buy milk`

#### Scenario: An unsaved buffer

- **WHEN** a client opens today's journal, types `- NOW Write` without saving, and runs the command
- **THEN** the answer holds the task

#### Scenario: A date that is not a day

- **WHEN** a client runs the command with `{"date": "soon"}`
- **THEN** the server answers with an error
