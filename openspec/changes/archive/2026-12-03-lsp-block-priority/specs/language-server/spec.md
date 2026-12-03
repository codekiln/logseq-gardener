## ADDED Requirements

### Requirement: Set a block's priority

The `initialize` response SHALL list `lsg.setPriority` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument`, `position` or `range`, and `priority`, one of `A`, `B` and `C`. The server SHALL send one `workspace/applyEdit` with the index's replacements, labelled with the title, carrying the buffer's version when the document is open and using the negotiated position encoding. For a position it SHALL answer with `from`, `to` and `title`, and for a range with `steps` and `title`. The title SHALL be `Set priority A`, or `Set priority A on 3 blocks` for three blocks.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.setPriority`

#### Scenario: A block in a file that is not open

- **WHEN** a client runs `lsg.setPriority` with `B` and then `A` on `- Pear tart` in `pages/Recipes.md` and applies each edit
- **THEN** the line reads `- [#B] Pear tart` and then `- [#A] Pear tart`, and each edit has a null version

#### Scenario: A range in an open buffer

- **WHEN** a client that uses UTF-16 positions opens `pages/Recipes.md` at version 3 with `- TODO 🍎 Ideas` and runs the command with `C` on a range over that block and the two under it
- **THEN** one edit with version 3 writes `[#C] ` after `TODO ` and before the text of the two nested blocks, and the answer's title is `Set priority C on 3 blocks`

### Requirement: Refuse a priority with a reason

For a position or range the index refuses, the server SHALL answer `lsg.setPriority` with an error, send no `workspace/applyEdit`, and send a `window/showMessage` warning that holds the reason. For a document outside the garden, a missing argument or a priority other than `A`, `B` and `C`, it SHALL answer with an error and send no edit.

#### Scenario: The priority is set already

- **WHEN** a client runs the command with `A` on `- [#A] Pear tart`
- **THEN** the server answers with an error, sends a warning that says the block has priority A and sends no edit

#### Scenario: Another letter

- **WHEN** a client runs the command with `D`
- **THEN** the server answers with an error that names `A`, `B` and `C`

### Requirement: Neovim sets a block's priority

The page `lsg/How To/Edit a Garden in Neovim` SHALL give a Neovim user command, `:LsgPriority`, that takes the letter and an optional line range and runs `lsg.setPriority`. `mise run lsp:nvim-check` SHALL run that command with the documented configuration and fail unless `- Ideas` reads `- [#B] Ideas` after `:LsgPriority B`, and a range of three lines gets `[#A]` on each block after `:LsgPriority A`.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports what `:LsgPriority` wrote, and the task exits with status 0
