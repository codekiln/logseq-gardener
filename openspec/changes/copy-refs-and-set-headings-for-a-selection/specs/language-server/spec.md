## MODIFIED Requirements

### Requirement: Copy a reference to the block at a position

The `initialize` response SHALL list `lsg.blockReference` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument` and either `position` or `range`. For `workspace/executeCommand` with a position, the server SHALL answer, from the index's reference to the block at that position, with `id`, `reference` as `((id))`, `embed` as `{{embed ((id))}}` and `wroteId`.

With a range, the server SHALL take every block that has a line of its own in the range, in the order of the page, as Logseq 0.10.15's "Copy block refs" and "Copy block embeds" take the blocks of a selection ([`copy-block-refs` and `copy-block-embeds` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L1016-L1064)). It SHALL answer with `ids`, the id of each block; `reference`, one `- ((id))` line for each block, indented with a tab for each level below the first and joined by a blank line; `embed`, one `{{embed ((id))}}` line for each block, joined by a blank line; and `wroteIds`, the number of id lines it wrote. It SHALL count levels as Logseq does: a block before the selection's first top-level block counts from the first block's level, which drops to the level of any shallower block among them, and every other block keeps its own depth. The command copies references to blocks and decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.blockReference`

#### Scenario: A block that writes an id

- **WHEN** a client runs `lsg.blockReference` at `An apple is red or green.` in `pages/Fruit___Apple.md` of the LSP fixture garden
- **THEN** the answer holds the `reference` `((66f1a2b0-0000-4000-8000-000000000001))`, `wroteId` is false and the server sends no `workspace/applyEdit`

#### Scenario: A range of blocks

- **WHEN** a client runs `lsg.blockReference` on a range from `- An apple` to the `id::` line of `Store apart from [[Fruit/Pear]].` in `pages/Fruit___Apple.md`
- **THEN** the answer's `reference` is `- ((<red>))`, a blank line, `- ((<new>))`, a blank line and a tab before `- ((<store>))`, its `embed` holds the three embeds joined the same way, and one edit writes the new id under `- Keeps for months in a cool cellar.`

### Requirement: Write the id of a referenced block without one

For a block that writes no id, the server SHALL send `workspace/applyEdit` with the id line before it answers `lsg.blockReference`, carrying the buffer's version when the document is open, and `wroteId` SHALL be true. For a range, the server SHALL write the id line of every block of the range that has none in one `workspace/applyEdit`. The command SHALL follow unsaved edits of the document.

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

For a position or range the index refuses, a document outside the garden or a missing argument, the server SHALL answer `lsg.blockReference` with an error and send no `workspace/applyEdit`. For a position or range the index refuses, it SHALL also send a `window/showMessage` warning that holds the reason.

#### Scenario: The page properties

- **WHEN** a client runs the command on the `alias::` line at the top of `pages/Fruit___Apple.md`
- **THEN** the answer is an error, and a `window/showMessage` warning says that the cursor is in no block

#### Scenario: A range in the page properties

- **WHEN** a client runs the command on a range from `alias::` to `tags::` in `pages/Fruit___Apple.md`
- **THEN** the answer is an error that says the range holds no block, and the server sends no edit

### Requirement: Neovim copies a block reference

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg ref` and `:Lsg embed` and their keys, which run `lsg.blockReference` at the cursor, or on the lines of a visual selection or a line range, and put the reference, or the embed, in the unnamed register and the system clipboard. For a range, the unnamed register SHALL hold the references as whole lines and the embeds as characters. `mise run lsp:nvim-check` SHALL run them with the plugin and fail unless `:Lsg ref` copies a reference, the buffer gains the id line, a second run copies the same reference, `:Lsg embed` copies the embed, and `\yr` on a visual selection of two blocks copies both references as whole lines and writes the missing id.

#### Scenario: A block without an id in Neovim

- **WHEN** the task runs `:Lsg ref` on `- Pear tart` in `pages/Recipes.md`
- **THEN** the unnamed register holds `((<id>))` and the buffer holds `  id:: <id>` after `  type:: recipe`

#### Scenario: A visual selection in Neovim

- **WHEN** the task selects `- Pear tart` and its child `- {{embed [[Fruit/Pear]]}}` with `V` and types `\yr`
- **THEN** the unnamed register holds `- ((<tart>))`, a blank line and a tab before `- ((<new>))`, linewise, and the child gains `id:: <new>`

## ADDED Requirements

### Requirement: Set a block's heading

The `initialize` response SHALL list `lsg.setHeading` in `executeCommandProvider.commands`. The command's one argument SHALL hold `textDocument`, `position` or `range`, and `heading`, one of `1` to `6`, `auto` and `none`. The server SHALL set the heading of the block at the position, or of every block that has a line of its own in the range, as Logseq 0.10.15's heading menu does in a Markdown page ([`set-heading-aux!` in `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L3822-L3862), [the menu for a selection in `content.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/content.cljs#L32-L40)):

- It SHALL read a block's heading from its `heading::` property first, then from the `#` marks that start its text.
- A level SHALL write that many `#` marks and a space after the bullet, in place of any marks there, and remove a `heading::` line.
- `auto` SHALL write `heading:: true` after the block's other property lines, or in place of its `heading::` line, and remove the marks.
- `none` SHALL remove the marks and the `heading::` line.

The server SHALL send one `workspace/applyEdit` with all the edits, labelled with the title, carrying the buffer's version when the document is open and using the negotiated position encoding. For a position it SHALL answer with `from`, `to` and `title`, and for a range with `steps`, one of those for each block that changes, and `title`. The title SHALL be `Set heading 2`, `Set auto heading` or `Remove heading`, followed by ` on 3 blocks` for a range of three blocks that change. A block that has the heading already, and a block whose first line holds no text for a level, such as a code fence, SHALL stay as they are. The command decides no page that lsg knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `executeCommandProvider.commands` holds `lsg.setHeading`

#### Scenario: A level, then auto, then none

- **WHEN** a client runs `lsg.setHeading` with `2`, then `auto`, then `none` on `- Pear tart` in `pages/Recipes.md` and applies each edit
- **THEN** the block reads `- ## Pear tart`, then `- Pear tart` with `heading:: true` after `type:: recipe`, then `- Pear tart` with no `heading::` line

#### Scenario: A range in an open buffer

- **WHEN** a client opens `pages/Recipes.md` and runs the command with `3` on a range over `- Ideas` and the block under it
- **THEN** one edit with two changes writes `### ` in each block, and the answer's title is `Set heading 3 on 2 blocks`

### Requirement: Refuse a heading with a reason

For a position or range the index refuses, the server SHALL answer `lsg.setHeading` with an error, send no `workspace/applyEdit`, and send a `window/showMessage` warning that holds the reason. For a document outside the garden, a missing argument or a heading other than `1` to `6`, `auto` and `none`, it SHALL answer with an error and send no edit.

#### Scenario: No heading to remove

- **WHEN** a client runs the command with `none` on `- Ideas`, which has no heading
- **THEN** the server answers with an error, sends a warning that says the block has no heading and sends no edit

#### Scenario: Another heading

- **WHEN** a client runs the command with `7`
- **THEN** the server answers with an error that names heading 1 to 6, auto and none

### Requirement: Neovim sets a block's heading

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL give `:Lsg heading` and its key, which take the heading and an optional line range and run `lsg.setHeading`. `mise run lsp:nvim-check` SHALL fail unless `:Lsg heading 2` turns `- Ideas` into `- ## Ideas`, and `3\H` on a visual selection of two blocks writes `### ` in each.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the output reports what `:Lsg heading 2` and the visual `3\H` wrote, and the task exits with status 0
