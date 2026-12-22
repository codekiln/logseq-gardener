## ADDED Requirements

### Requirement: Check or uncheck a task

The `initialize` response SHALL list `lsg.toggleTaskDone` in `executeCommandProvider.commands`. The command SHALL take the argument `lsg.cycleTask` takes, SHALL send its edit as `lsg.cycleTask` does, with the index's plan for a click on a task's checkbox in place of the next task state, and SHALL answer as `lsg.cycleTask` does. For a position or a range the index refuses, the server SHALL answer with an error, send no `workspace/applyEdit` and send a `window/showMessage` warning that holds the reason.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.toggleTaskDone`

#### Scenario: A TODO in a file that is not open

- **WHEN** a client runs `lsg.toggleTaskDone` twice on `- TODO Pear tart` in `pages/Recipes.md` of a garden that starts tasks with `TODO`, applying each edit
- **THEN** the answers hold the titles `Mark as DONE` and `Mark as TODO`, and the file ends as it began

#### Scenario: A range in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- TODO Plan 🍎` with the nested blocks `- DONE Sow`, `- Rest` and `- LATER Reap` in an open buffer at version 2, and runs the command on a range over them
- **THEN** the server sends one edit that carries version 2, holds two replacements and is labelled `Mark 2 blocks as DONE`

#### Scenario: A CANCELED task

- **WHEN** a client runs the command on `- CANCELED Pie`
- **THEN** the server answers with an error and sends a warning that says the block is no task with a checkbox
