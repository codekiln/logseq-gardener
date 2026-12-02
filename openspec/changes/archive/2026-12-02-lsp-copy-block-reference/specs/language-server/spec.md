## ADDED Requirements

### Requirement: Copy a reference to the block at a position

The `initialize` response SHALL list `lsg.blockReference` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument` and `position`. For `workspace/executeCommand` with that command, the server SHALL answer, from the index's reference to the block at that position, with `id`, `reference` as `((id))`, `embed` as `{{embed ((id))}}` and `wroteId`.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.blockReference`

#### Scenario: A block that writes an id

- **WHEN** a client runs `lsg.blockReference` at `An apple is red or green.` in `pages/Fruit___Apple.md` of the LSP fixture garden
- **THEN** the answer holds the `reference` `((66f1a2b0-0000-4000-8000-000000000001))`, `wroteId` is false and the server sends no `workspace/applyEdit`

### Requirement: Write the id of a referenced block without one

For a block that writes no id, the server SHALL send `workspace/applyEdit` with the id line before it answers `lsg.blockReference`, carrying the buffer's version when the document is open, and `wroteId` SHALL be true. The command SHALL follow unsaved edits of the document.

#### Scenario: A block without an id in an open buffer

- **WHEN** a client has `pages/Fruit___Apple.md` open at version 7 and runs the command at `Keeps for months in a cool cellar.`
- **THEN** the server sends `workspace/applyEdit` for version 7 that inserts `  id:: <id>` on the line after the block's first line, and answers with `((<id>))` and `wroteId` true

#### Scenario: The same block again

- **WHEN** the buffer holds the new id line and the client runs the command on that block again
- **THEN** the answer holds the same id, `wroteId` is false and the server sends no second edit

#### Scenario: A nested block in a file that is not open

- **WHEN** a client that uses UTF-16 positions runs the command after the `🍎` of `Café 🍎 notes` in `pages/Recipes.md`
- **THEN** the edit carries no version and inserts `\t  id:: <id>` after that block's line

### Requirement: Positions without a block reference

For a position the index refuses, a document outside the garden or a missing argument, the server SHALL answer `lsg.blockReference` with an error and send no `workspace/applyEdit`. For a position the index refuses, it SHALL also send a `window/showMessage` warning that holds the reason.

#### Scenario: The page properties

- **WHEN** a client runs the command on the `alias::` line at the top of `pages/Fruit___Apple.md`
- **THEN** the answer is an error, and a `window/showMessage` warning says that the cursor is in no block

### Requirement: Neovim copies a block reference

The page `lsg/How To/Edit a Garden in Neovim` SHALL give a Neovim user command, `:LsgCopyBlockRef`, that runs `lsg.blockReference` at the cursor and puts the reference in the unnamed register and the system clipboard, or the embed with `!`. `mise run lsp:nvim-check` SHALL run that command with the documented configuration and fail unless it copies a reference, the buffer gains the id line, a second run copies the same reference and `:LsgCopyBlockRef!` copies the embed.

#### Scenario: A block without an id in Neovim

- **WHEN** the task runs `:LsgCopyBlockRef` on `- Pear tart` in `pages/Recipes.md`
- **THEN** the unnamed register holds `((<id>))` and the buffer holds `  id:: <id>` after `  type:: recipe`
