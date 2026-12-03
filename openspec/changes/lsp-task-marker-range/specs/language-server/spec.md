## MODIFIED Requirements

### Requirement: Move a block to its next task state

The `initialize` response SHALL list `lsg.cycleTask` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument` and either `position` or `range`. For `workspace/executeCommand` with a `position`, the server SHALL send `workspace/applyEdit` with the index's replacement for the block at that position, labelled with the title, and SHALL answer with `from`, `to` and `title`. The title SHALL be `Mark as <marker>`, or `Remove the DONE marker`.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.cycleTask`

#### Scenario: A block in a file that is not open

- **WHEN** a client runs `lsg.cycleTask` on `- Pear tart` in `pages/Recipes.md` of a copy of the LSP fixture garden that sets `:preferred-workflow :todo` and `:feature/enable-timetracking? false`, applies the edit and reports the file, four times
- **THEN** the answers hold the titles `Mark as TODO`, `Mark as DOING`, `Mark as DONE` and `Remove the DONE marker`, each edit has a null version, and the file ends as it began

## ADDED Requirements

### Requirement: Move every block of a range to its next task state

For `lsg.cycleTask` with a `range`, the server SHALL send one `workspace/applyEdit` that holds the index's replacement for each block of the range that changes, labelled with the plan's title. The edit SHALL carry the buffer's version when the document is open and SHALL use the position encoding the client negotiated. The server SHALL answer with `steps`, which holds `from`, `to` and `title` for each of those blocks, with `clocked`, the number of blocks left for a clock line, and with `title`.

#### Scenario: A range in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- TODO Plan 🍎` with the nested blocks `- DOING Sow`, an empty bullet, `- DONE Reap` and `- Rest` in an open buffer of `pages/Recipes.md` at version 2, and runs the command with a range from that line to the start of the line after `- Rest`
- **THEN** the server sends one edit request that carries version 2, holds four replacements and is labelled `Move 4 blocks to their next task state`, and the answer holds four steps and `clocked` 0

#### Scenario: A range in a file that is not open

- **WHEN** a client runs the command with a range inside the property line of `- Pear tart` in a garden whose workflow starts with `TODO`
- **THEN** the edit has a null version and writes `TODO ` before `Pear tart`, and the answer's title is `Mark as TODO`

### Requirement: Say which blocks of a range stay as they are

When the plan of a range counts blocks left for a clock line, the server SHALL send a `window/showMessage` warning that holds the count and names `:feature/enable-timetracking? false`. For a range the index refuses, the server SHALL answer with an error, send a `window/showMessage` warning that holds the reason and send no `workspace/applyEdit`. An argument with neither `position` nor `range` SHALL get an error.

#### Scenario: A garden that tracks time

- **WHEN** a client runs the command on a range that covers `- TODO Sow`, `- DONE Reap` and `- Ideas` in a garden that leaves time tracking on
- **THEN** the answer holds two steps and `clocked` 1, and the server sends a warning that says it left 1 block of the range

#### Scenario: A range without a block that changes

- **WHEN** a client runs the command on a range that covers the page properties of `pages/Recipes.md`
- **THEN** the server answers with an error that says no block in the range holds text to mark, and sends no edit

### Requirement: Neovim moves the blocks of a range

The `:LsgTask` command on the page `lsg/How To/Edit a Garden in Neovim` SHALL take a line range and run `lsg.cycleTask` with a range from the start of its first line to the start of the line after its last, and the page SHALL give a visual-mode key for it. `mise run lsp:nvim-check` SHALL run that command on a range of three lines of the fixture garden, which tracks time, and fail unless each line reads as the scenario says.

#### Scenario: The three lines

- **WHEN** the check runs `:LsgTask` on the lines of `- Ideas`, a `DONE` block and a `LATER` block
- **THEN** the first line reads `- LATER Ideas`, the `DONE` block has no marker and the `LATER` block stays as it is

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports that `:LsgTask` with a range wrote `LATER` on `- Ideas` and took `DONE` from the block under it, and the task exits with status 0
