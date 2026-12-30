## MODIFIED Requirements

### Requirement: Write a new block id from completion

When the server offers a block that writes no id, the item's text edit SHALL cover the text typed after `((` up to the cursor and write it back unchanged, so a client that previews the selected item in the line, as blink.cmp does, writes no id there. The item SHALL carry no `additionalTextEdits` and SHALL carry the command `lsg.writeBlockId` with the block's file, the block's offset, its first line, the new id, and a `reference` that names the document being completed, the offset after `((` and the typed text. This matches Logseq 0.10.15, which writes a block's `id::` only when a person chooses the block (`block-on-chosen-handler` in `src/main/frontend/handler/editor.cljs`).

#### Scenario: The item leaves the typed text

- **WHEN** a client completes `((cool` in `- See ((cool))` in `pages/Recipes.md`
- **THEN** the item for `Keeps for months in a cool cellar.` has a text edit that writes `cool` over `cool`, no `additionalTextEdits`, and the command `lsg.writeBlockId`

#### Scenario: A block in the same buffer

- **WHEN** a client completes `((cool` in `pages/Fruit___Apple.md` and picks `Keeps for months in a cool cellar.`
- **THEN** the item carries the command `lsg.writeBlockId` with a new id and no `additionalTextEdits`

### Requirement: Run the block id command

The `initialize` response SHALL list `lsg.writeBlockId` in `executeCommandProvider.commands`. For `workspace/executeCommand` with that command, the server SHALL send `workspace/applyEdit` with the id line, carrying the buffer's version when the file is open and `null` otherwise. When the argument holds a `reference`, the server SHALL also replace the typed text after `((` and the text after the cursor that completion replaced, such as the rest of the name and `))`, with the new id and `))`, and SHALL send the id line and the reference in one `workspace/applyEdit` labelled `Reference the block`. When the index refuses the id line, or the document no longer holds `((` and the typed text at the reference's offset, the server SHALL answer with an error, show the reason with `window/showMessage`, and send no edit.

#### Scenario: A closed file

- **WHEN** a client runs the command of the item for `Keeps for months in a cool cellar.` after completing `((cool` in `- See ((cool))` in `pages/Recipes.md`, and `pages/Fruit___Apple.md` is not open
- **THEN** the server sends one workspace edit that inserts the id line in `pages/Fruit___Apple.md` with version `null` and turns the line in `pages/Recipes.md` into `- See ((<id>))`

#### Scenario: The cursor inside the name

- **WHEN** the person accepts the item with the cursor in `- See ((coo|l))`
- **THEN** the line becomes `- See ((<id>))`, with no text of the name after the reference

#### Scenario: The same buffer

- **WHEN** a client runs the command of the item for that block after completing `((cool` at the end of `pages/Fruit___Apple.md`
- **THEN** one edit of `pages/Fruit___Apple.md` inserts `  id:: <id>` under the block and turns the last line into `- See ((<id>))`

#### Scenario: An open, unsaved buffer

- **WHEN** the file is open with unsaved edits above the block
- **THEN** the edit's range follows the buffer's text and carries the buffer's version

#### Scenario: The block changed

- **WHEN** the block's first line no longer matches the command's
- **THEN** the server answers with an error, shows the reason, and sends no edit

#### Scenario: The typed text changed

- **WHEN** the person replaced `((cool))` before the command ran
- **THEN** the server answers with an error, shows the reason, and sends no edit

### Requirement: Neovim writes a block id

`mise run lsp:nvim-check` SHALL complete `((` in a fixture page with the documented configuration, pick a block without an id in another file, apply the item's text edit, run its command, and fail unless that file gains the `id::` line and the buffer holds the reference.

#### Scenario: The check writes an id

- **WHEN** the task picks `Keeps for months in a cool cellar.` from `pages/Recipes.md`
- **THEN** `pages/Fruit___Apple.md` holds an `id::` line under that block, and the reference in `pages/Recipes.md` names the same id

### Requirement: Run the block reference journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` blocks with an id that the garden references and that no other block writes, and up to `--per-kind` blocks of the latest journals without an id, each with at least three words of plain text. For each block it SHALL, in today's journal, type `- See ((` and the block's first three words, then one more word at a time, until completion lists the block among its first ten items; accept the item by applying its text edit and `additionalTextEdits` and running its command; check that the line then holds `((id))`, with the block's own id when it has one; for a block without an id, check that the block's file holds the new id under the block; and check that hover on the reference shows the block's text and that go to definition opens the block's file at the block. Finding the block after its first three words SHALL be reported, not checked. The journey SHALL write every step's detail as valid UTF-8.

#### Scenario: A block without an id in another file

- **WHEN** the journey samples a journal block without an id, in a file other than today's journal, and accepts its completion item
- **THEN** the item's `lsg.writeBlockId` command writes the reference and `id::` with the new id under the block, and hover and go to definition then find the block

#### Scenario: A block without an id in today's journal

- **WHEN** the journey samples a block without an id from the journal that is today's journal, and accepts its completion item
- **THEN** the item's command writes `id::` and the new id under the block in the buffer and the reference with that id, and hover and go to definition then find the block
