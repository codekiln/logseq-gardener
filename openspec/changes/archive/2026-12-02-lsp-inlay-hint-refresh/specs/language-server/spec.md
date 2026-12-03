## ADDED Requirements

### Requirement: Ask the client to fetch inlay hints again

After each change to the index, the server SHALL compare the inlay hints of every open document with the hints that document had after the change before. When the hints of an open document differ, and the change was no `textDocument/didOpen` or `textDocument/didChange` of that document, the server SHALL send one `workspace/inlayHint/refresh` request. The server SHALL send the request only to a client whose `initialize` request announces `workspace.inlayHint.refreshSupport`.

#### Scenario: The referenced block changes in another buffer

- **WHEN** a client has `pages/Fruit___Pear.md` and `pages/Fruit___Apple.md` of the LSP fixture garden open and changes `An apple is red or green.` to `An apple is gold.` in `pages/Fruit___Apple.md`
- **THEN** the server sends one `workspace/inlayHint/refresh`, and the inlay hint of `pages/Fruit___Pear.md` has the label `An apple is gold.`

#### Scenario: An edit that changes no hint

- **WHEN** the client then changes `Keeps for months in a cool cellar.`, a block that no open document references
- **THEN** the server sends no request

#### Scenario: A buffer closes without saving

- **WHEN** the client closes `pages/Fruit___Apple.md` with the unsaved change to the referenced block
- **THEN** the server sends one `workspace/inlayHint/refresh`, and the label is `An apple is red or green.` again

#### Scenario: An edit of the document that shows the hint

- **WHEN** a client with only `pages/Fruit___Pear.md` open adds a block embed to it
- **THEN** the server sends no request

#### Scenario: The referenced block changes on disk

- **WHEN** a client has `pages/Fruit___Pear.md` open, `pages/Fruit___Apple.md` changes on disk so that the referenced block reads `An apple is gold.`, and the client reports the change
- **THEN** the server sends one `workspace/inlayHint/refresh`

#### Scenario: A client without refresh support

- **WHEN** a client that does not announce `workspace.inlayHint.refreshSupport` changes the referenced block in another buffer
- **THEN** the server sends no request, and a request for the inlay hints of `pages/Fruit___Pear.md` gets the new label

### Requirement: Neovim shows a referenced block's new text

`mise run lsp:nvim-check` SHALL change the referenced block of the block embed in `pages/Recipes.md` in a buffer of `pages/Fruit___Apple.md`, and fail unless Neovim then holds the hint of the block's new first line for `pages/Recipes.md`.

#### Scenario: A hint follows a change in another buffer

- **WHEN** the task changes `Store apart from [[Fruit/Pear]].` to `Store in the dark.` in its buffer of `pages/Fruit___Apple.md`
- **THEN** `vim.lsp.inlay_hint.get()` for `pages/Recipes.md` holds one hint with the label `Store in the dark.`
