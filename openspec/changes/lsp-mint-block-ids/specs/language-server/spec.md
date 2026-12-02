## ADDED Requirements

### Requirement: Write a new block id from completion

When the server offers a block that writes no id, the item SHALL insert the new id and `))`. When the block is in the buffer being completed, the item SHALL write the id line with `additionalTextEdits`. When it is in another file, the item SHALL carry the command `lsg.writeBlockId` with the file, the block's offset, its first line and the new id.

#### Scenario: A block in the same buffer

- **WHEN** a client completes `((cool` in `pages/Fruit___Apple.md` and picks `Keeps for months in a cool cellar.`
- **THEN** the item's `additionalTextEdits` insert `  id:: <id>` after that block's first line, and its text edit inserts `<id>))`

#### Scenario: A block in another file

- **WHEN** a client completes `((cool` in `pages/Recipes.md` and picks the same block
- **THEN** the item carries the command `lsg.writeBlockId` and no `additionalTextEdits`

### Requirement: Run the block id command

The `initialize` response SHALL list `lsg.writeBlockId` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command, the server SHALL send `workspace/applyEdit` with the id line, carrying the buffer's version when the file is open and `null` otherwise. When the index refuses the write, the server SHALL answer with an error and show the reason with `window/showMessage`.

#### Scenario: A closed file

- **WHEN** a client runs `lsg.writeBlockId` for a block in a file that is not open
- **THEN** the server sends one `workspace/applyEdit` whose edit inserts the id line in that file, with version `null`

#### Scenario: An open, unsaved buffer

- **WHEN** the file is open with unsaved edits above the block
- **THEN** the edit's range follows the buffer's text and carries the buffer's version

#### Scenario: The block changed

- **WHEN** the block's first line no longer matches the command's
- **THEN** the server answers with an error, shows the reason, and sends no edit

### Requirement: Neovim writes a block id

`mise run lsp:nvim-check` SHALL complete `((` in a fixture page with the documented configuration, pick a block without an id in another file, and fail unless that file gains the `id::` line and the buffer holds the reference.

#### Scenario: The check writes an id

- **WHEN** the task picks `Keeps for months in a cool cellar.` from `pages/Recipes.md`
- **THEN** `pages/Fruit___Apple.md` holds an `id::` line under that block, and the reference in `pages/Recipes.md` names the same id
