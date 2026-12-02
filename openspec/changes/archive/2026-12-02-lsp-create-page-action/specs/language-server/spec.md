## ADDED Requirements

### Requirement: Offer to create the file of a page

The `initialize` response SHALL hold `codeActionProvider` with the kind `refactor`. For `textDocument/codeAction`, the server SHALL answer with one action of the kind `refactor` for each page the index lists as without a file in the requested range, titled `Create the page <name>`, or `Create the journal <title>` for a journal. The request SHALL follow unsaved edits of the document.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `codeActionProvider.codeActionKinds` holds `refactor`

#### Scenario: A link to a page without a file

- **WHEN** a client asks for code actions with the cursor in `[[Fruit/Quince]]` in `pages/Recipes.md` of the LSP fixture garden
- **THEN** the answer holds one action, titled `Create the page Fruit/Quince`

#### Scenario: A link to a page with a file

- **WHEN** a client asks with the cursor in `[[Malus]]` in `pages/Recipes.md`
- **THEN** the answer is empty

#### Scenario: A whole page

- **WHEN** a client asks for the whole of `pages/Recipes.md`
- **THEN** the answer holds the actions for `Category`, `sweet` and `Fruit/Quince`, in that order

#### Scenario: A date typed in an unsaved buffer

- **WHEN** a client that uses UTF-16 positions types `[[2026-01-04]]` after `🍎` in an open buffer and asks with the cursor in the date
- **THEN** the answer holds one action, titled `Create the journal Jan 4th, 2026`, for `journals/2026_01_04.md`

### Requirement: The action's edit creates the file with one empty bullet

Each action SHALL carry a workspace edit with two document changes in this order: a `create` of the file Logseq would create, with `ignoreIfExists` true and `overwrite` false, and a text edit with a null version that inserts `-` at the start of that file. The server SHALL write no file.

#### Scenario: Apply the edit

- **WHEN** a client applies the edit of `Create the page Fruit/Quince` and reports the new file
- **THEN** `pages/Fruit___Quince.md` holds `-`, and a second request on the same link answers with no action

#### Scenario: An empty file at the path

- **WHEN** `pages/Fruit___Quince.md` exists and is empty, and a client applies the edit
- **THEN** the file holds `-`

### Requirement: Requests that get no action

The server SHALL answer `textDocument/codeAction` with an empty list for a client that does not list `create` in `workspace.workspaceEdit.resourceOperations`, for a request whose `only` list holds no kind that takes `refactor`, for a document outside the garden, and for a page when a file that holds text is at the path Logseq would create.

#### Scenario: An editor that creates no files

- **WHEN** a client that lists only `rename` and `delete` asks for the whole of `pages/Recipes.md`
- **THEN** the answer is empty

#### Scenario: A request for quick fixes

- **WHEN** a client asks with `only` set to `quickfix`
- **THEN** the answer is empty, and with `only` set to `refactor` it holds the actions

#### Scenario: A file the server has not read

- **WHEN** another program writes text to `pages/Fruit___Quince.md` and the client asks before it reports the change
- **THEN** the answer on `[[Fruit/Quince]]` is empty

### Requirement: Neovim creates the file of a linked page

The page `lsg/How To/Edit a Garden in Neovim` SHALL say how to open the code action menu on a link to a page without a file and that `:wall` writes the new file. `mise run lsp:nvim-check` SHALL run `vim.lsp.buf.code_action` with the documented configuration and fail unless the new file's buffer holds `-`, the cursor's buffer stays the same, `:wall` writes the file and the server then offers no action on the link.

#### Scenario: A link in Neovim

- **WHEN** the task applies the code action on `[[Fruit/Quince]]` in `pages/Recipes.md` and runs `:wall`
- **THEN** `pages/Fruit___Quince.md` holds `-` and the current buffer is still `pages/Recipes.md`
