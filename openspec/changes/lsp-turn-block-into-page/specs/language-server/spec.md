## ADDED Requirements

### Requirement: Offer to turn a block into a page

The `initialize` response SHALL list `refactor.extract` among `codeActionProvider.codeActionKinds`. For `textDocument/codeAction`, when the index plans turning the block at the requested range into a page, the server SHALL answer with one action of the kind `refactor.extract`, titled `Turn into the page <name>`, or `Turn into the journal <title>` for a journal, after the actions that create a page's file. The request SHALL follow unsaved edits of the document.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `codeActionProvider.codeActionKinds` holds `refactor` and `refactor.extract`

#### Scenario: A block with nested blocks

- **WHEN** a client asks for code actions with the cursor in `Pear tart` in `pages/Recipes.md` of the LSP fixture garden
- **THEN** the answer holds one action, titled `Turn into the page Pear tart`, of the kind `refactor.extract`

#### Scenario: A cursor on the block's property line

- **WHEN** a client asks with the cursor in `type:: recipe` under `- Pear tart`
- **THEN** the answer holds the same action

#### Scenario: Blocks that offer nothing

- **WHEN** a client asks with the cursor in `Apple cake`, whose first line holds tags, in a block without nested blocks, and in a nested block of `- Pear tart`
- **THEN** each answer is empty

#### Scenario: A block that is one link to a page without a file

- **WHEN** an unsaved buffer holds `- [[Fruit/Quince]]` with a nested block and a client asks with the cursor in the link
- **THEN** the answer holds `Create the page Fruit/Quince` and then `Turn into the page Fruit/Quince`

### Requirement: The action's edit moves the nested blocks to the new page

The action SHALL carry a workspace edit with three document changes in this order: a `create` of the file Logseq would create, with `ignoreIfExists` true and `overwrite` false; a text edit with a null version that inserts the new file's text at the start of that file; and a text edit with a null version that applies the plan's edits to the requested document, in the position encoding the client negotiated. The server SHALL write no file.

#### Scenario: Apply the edit

- **WHEN** a client applies the edit of `Turn into the page Pear tart` and reports both files
- **THEN** `pages/Pear tart.md` holds `- {{embed [[Fruit/Pear]]}}` and `- First made on [[Jan 2nd, 2026]], again on [[2026-01-03]].`, `pages/Recipes.md` holds `- [[Pear tart]]` with `type:: recipe` and then `- Ideas`, and a second request on the block answers with no action

#### Scenario: A collapsed block typed in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `- TODO 🍎 Café plans` with `collapsed:: true` and nested blocks in an open buffer and asks with the cursor in `Café plans`
- **THEN** the action is titled `Turn into the page 🍎 Café plans`, and its edits to the buffer replace `🍎 Café plans` with `[[🍎 Café plans]]`, remove the `collapsed:: true` line and remove the nested blocks, with ranges in UTF-16 positions

### Requirement: Requests that turn no block into a page

The server SHALL answer with no action that turns a block into a page for a client that does not list `create` in `workspace.workspaceEdit.resourceOperations`, for a request whose `only` list holds neither `refactor.extract` nor a kind above it, and when a file that holds text is at the path Logseq would create. An `only` entry SHALL take a kind when it names that kind or a kind above it, so `refactor` takes `refactor.extract`, and `refactor.extract` takes no action of the kind `refactor`.

#### Scenario: The only list

- **WHEN** a client asks on `Pear tart` with `only` set to `refactor`, and then to `refactor.extract`
- **THEN** each answer holds `Turn into the page Pear tart`, and with `only` set to `quickfix`, `refactor.inline` or `refactor.extract.function` the answer is empty

#### Scenario: An editor that creates no files

- **WHEN** a client that lists only `rename` and `delete` asks on `Pear tart`
- **THEN** the answer is empty

#### Scenario: A file the server has not read

- **WHEN** another program writes text to `pages/Pear tart.md` and the client asks before it reports the change
- **THEN** the answer on `Pear tart` is empty

### Requirement: Neovim turns a block into a page

The page `lsg/How To/Edit a Garden in Neovim` SHALL say how to open the code action menu on a block with nested blocks, what the action changes and that `:wall` writes both files. `mise run lsp:nvim-check` SHALL run `vim.lsp.buf.code_action` with the documented configuration on `- Pear tart` and fail unless the new file's buffer holds the nested blocks, the block's line reads `- [[Pear tart]]`, the nested blocks are gone from the page and `:wall` writes the new file.

#### Scenario: A block in Neovim

- **WHEN** the task applies the code action on `- Pear tart` in `pages/Recipes.md` and runs `:wall`
- **THEN** `pages/Pear tart.md` holds the two nested blocks at the top level and the line in `pages/Recipes.md` reads `- [[Pear tart]]`
