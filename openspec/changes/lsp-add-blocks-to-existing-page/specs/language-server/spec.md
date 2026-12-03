## ADDED Requirements

### Requirement: Offer to add nested blocks to a page that has a file

For `textDocument/codeAction`, when the index plans adding the nested blocks of the block at the requested range to a page that has a file, the server SHALL answer with one action of the kind `refactor.extract`, titled `Add to the page <title>`, or `Add to the journal <title>` for a journal. The `only` list of the request SHALL take the action as it takes any action of that kind.

#### Scenario: A block that is one link to a page with a file

- **WHEN** a client asks for code actions with the cursor in `[[Fruit/Pear]]` in `pages/Fruit.md` of the LSP fixture garden, a block with the nested block `- also called [[Pyrus]]`
- **THEN** the answer holds one action, titled `Add to the page Fruit/Pear`, of the kind `refactor.extract`, whose edit inserts `- also called [[Pyrus]]` and a line break at the end of `pages/Fruit___Pear.md` and removes the nested block from `pages/Fruit.md`

#### Scenario: A block that names its own page

- **WHEN** an open buffer of `pages/Fruit.md` holds `- Fruit` with a nested block and a client asks with the cursor in `Fruit`
- **THEN** the answer is empty

#### Scenario: The only list

- **WHEN** a client asks on the same block with `only` set to `refactor`, and then to `refactor.extract`
- **THEN** each answer holds `Add to the page Fruit/Pear`

### Requirement: The action's edit adds the nested blocks to the page's file

The action SHALL carry a workspace edit with two document changes in this order: a text edit with a null version that applies the plan's edit to the page's file, and a text edit with a null version that applies the plan's edits to the requested document, both in the position encoding the client negotiated. The request SHALL follow unsaved edits of both documents. The server SHALL write no file.

#### Scenario: Apply the edit

- **WHEN** a client applies the edit of `Add to the page Fruit/Pear` and reports both files
- **THEN** `pages/Fruit___Pear.md` holds its earlier text and then `- also called [[Pyrus]]`, `pages/Fruit.md` holds `- [[Fruit/Pear]]` and then `- #recipes that use fruit are on [[Recipes]].`, and a second request on the block answers with no action

#### Scenario: Unsaved edits of both documents

- **WHEN** a client that uses UTF-16 positions types `- TODO fruit` with `collapsed:: true` and the nested block `- 🍎 Café` in an open buffer of `pages/Recipes.md`, types `- 🍐 unsaved` with no line break after it at the end of an open buffer of `pages/Fruit.md`, and asks with the cursor in `fruit`
- **THEN** the action is titled `Add to the page Fruit`, its first change inserts a line break and `- 🍎 Café` after `- 🍐 unsaved` with a range in UTF-16 positions, and its second change holds three edits, the first of which writes `[[fruit]]`

### Requirement: Neovim adds nested blocks to a page that has a file

The page `lsg/How To/Edit a Garden in Neovim` SHALL say that the code action menu offers `Add to the page <title>` on a block named after a page that has a file, and where the nested blocks go. `mise run lsp:nvim-check` SHALL run `vim.lsp.buf.code_action` with the documented configuration on `- [[Fruit/Pear]]` in `pages/Fruit.md` and check the result.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run lsp:nvim-check`
- **THEN** the task fails unless the buffer of `pages/Fruit___Pear.md` ends with the nested block, the nested block is gone from `pages/Fruit.md` and `:wall` writes the nested block to `pages/Fruit___Pear.md`
