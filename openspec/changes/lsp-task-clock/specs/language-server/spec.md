## MODIFIED Requirements

### Requirement: Refuse a task step with a reason

For a position the index refuses, a document outside the garden or a missing argument, the server SHALL answer `lsg.cycleTask` with an error and send no `workspace/applyEdit`. For a position the index refuses, it SHALL also send a `window/showMessage` warning that holds the reason.

#### Scenario: A garden that tracks time

- **WHEN** a client runs the command on `- TODO Pear tart` in a garden that leaves time tracking on
- **THEN** the server sends an edit that writes `DOING` and a logbook, and sends no warning

#### Scenario: The page properties

- **WHEN** a client runs the command with the cursor in the page properties of `pages/Recipes.md`
- **THEN** the server answers with an error and sends a warning that says the cursor is in no block

### Requirement: Neovim moves a block to its next task state

The page `lsg/How To/Edit a Garden in Neovim` SHALL give a Neovim user command, `:LsgTask`, that runs `lsg.cycleTask` at the cursor, and SHALL say which markers the cycle writes, which clock lines it writes, and when the server changes nothing. `mise run lsp:nvim-check` SHALL run that command with the documented configuration on `- Ideas` in the fixture garden, which tracks time, and fail unless the line reads `- LATER Ideas`, a second run writes `- NOW Ideas` with a logbook that holds an open clock line, and a third run writes `- DONE Ideas` and closes that line.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports that `:LsgTask` wrote `- LATER Ideas`, then `NOW` with an open clock line, then `DONE` with the closed line, and the task exits with status 0

### Requirement: Move every block of a range to its next task state

For `lsg.cycleTask` with a `range`, the server SHALL send one `workspace/applyEdit` that holds the index's replacements for each block of the range that changes, labelled with the plan's title. The edit SHALL carry the buffer's version when the document is open and SHALL use the position encoding the client negotiated. The server SHALL answer with `steps`, which holds `from`, `to` and `title` for each of those blocks, and with `title`.

#### Scenario: A range in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- TODO Plan 🍎` with the nested blocks `- DOING Sow`, an empty bullet, `- DONE Reap` and `- Rest` in an open buffer of `pages/Recipes.md` at version 2 of a garden without time tracking, and runs the command with a range from that line to the start of the line after `- Rest`
- **THEN** the server sends one edit request that carries version 2, holds four replacements and is labelled `Move 4 blocks to their next task state`, and the answer holds four steps

#### Scenario: A range in a file that is not open

- **WHEN** a client runs the command with a range inside the property line of `- Pear tart` in a garden whose workflow starts with `TODO`
- **THEN** the edit has a null version and writes `TODO ` before `Pear tart`, and the answer's title is `Mark as TODO`

### Requirement: Say which blocks of a range stay as they are

For a range the index refuses, the server SHALL answer with an error, send a `window/showMessage` warning that holds the reason and send no `workspace/applyEdit`. An argument with neither `position` nor `range` SHALL get an error.

#### Scenario: A garden that tracks time

- **WHEN** a client runs the command on a range that covers `- TODO Sow`, `- DOING Reap` with an open clock line, and `- Ideas` in a garden that leaves time tracking on
- **THEN** the answer holds three steps, the edit holds five replacements, and the server sends no warning

#### Scenario: A range without a block that changes

- **WHEN** a client runs the command on a range that covers the page properties of `pages/Recipes.md`
- **THEN** the server answers with an error that says no block in the range holds text to mark, and sends no edit

## ADDED Requirements

### Requirement: Clock lines at the computer's local time

`lsg.cycleTask` SHALL give the index the computer's local date and time of day for a step's clock line, and SHALL fall back to UTC when the operating system gives no local time. The server SHALL send the logbook replacements in the same `workspace/applyEdit` as the marker's.

#### Scenario: A task in a closed file goes through the cycle

- **WHEN** a client runs the command four times on `- Pear tart` in a garden that tracks time and whose workflow starts with `TODO`, applying each edit to the file
- **THEN** the file holds `- Pear tart`, then `  type:: recipe`, `  :LOGBOOK:`, a closed clock line whose times read as the local time and whose duration starts with `00:00:`, and `  :END:`

#### Scenario: A garden that writes minutes

- **WHEN** `logseq/config.edn` sets `:logbook/settings {:with-second-support? false}` and a client runs the command on `- TODO Pear tart`
- **THEN** the new clock line's time reads `yyyy-MM-dd EEE HH:mm`
