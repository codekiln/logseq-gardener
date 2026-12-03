## ADDED Requirements

### Requirement: Move a block to its next task state

The `initialize` response SHALL list `lsg.cycleTask` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument` and `position`. For `workspace/executeCommand` with that command, the server SHALL send `workspace/applyEdit` with the index's replacement for the block at that position, labelled with the title, and SHALL answer with `from`, `to` and `title`. The title SHALL be `Mark as <marker>`, or `Remove the DONE marker`.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.cycleTask`

#### Scenario: A block in a file that is not open

- **WHEN** a client runs `lsg.cycleTask` on `- Pear tart` in `pages/Recipes.md` of a copy of the LSP fixture garden that sets `:preferred-workflow :todo` and `:feature/enable-timetracking? false`, applies the edit and reports the file, four times
- **THEN** the answers hold the titles `Mark as TODO`, `Mark as DOING`, `Mark as DONE` and `Remove the DONE marker`, each edit has a null version, and the file ends as it began

### Requirement: The task edit follows the open buffer

The edit of `lsg.cycleTask` SHALL carry the buffer's version when the document is open, SHALL follow unsaved edits of the document and SHALL use the position encoding the client negotiated.

#### Scenario: A heading block typed in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- ## 🍎 Café plans` in an open buffer of `pages/Recipes.md` at version 4 and runs the command with the cursor in `Café plans`
- **THEN** the edit carries version 4 and inserts `TODO ` at character 6 of that line

### Requirement: Refuse a task step with a reason

For a position the index refuses, a document outside the garden or a missing argument, the server SHALL answer `lsg.cycleTask` with an error and send no `workspace/applyEdit`. For a position the index refuses, it SHALL also send a `window/showMessage` warning that holds the reason.

#### Scenario: A garden that tracks time

- **WHEN** a client runs the command on `- TODO Pear tart` in a garden that leaves time tracking on
- **THEN** the server answers with an error, sends a warning that names `:feature/enable-timetracking? false` and sends no edit

#### Scenario: The page properties

- **WHEN** a client runs the command with the cursor in the page properties of `pages/Recipes.md`
- **THEN** the server answers with an error and sends a warning that says the cursor is in no block

### Requirement: Neovim moves a block to its next task state

The page `lsg/How To/Edit a Garden in Neovim` SHALL give a Neovim user command, `:LsgTask`, that runs `lsg.cycleTask` at the cursor, and SHALL say which markers the cycle writes and when the server changes nothing. `mise run lsp:nvim-check` SHALL run that command with the documented configuration on `- Ideas` and fail unless the line reads `- LATER Ideas` and a second run, which the fixture garden's time tracking refuses, leaves it so.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports that `:LsgTask` wrote `- LATER Ideas`, and the task exits with status 0
