## ADDED Requirements

### Requirement: Inlay hints after block references

The `initialize` response SHALL advertise `inlayHintProvider`. For `textDocument/inlayHint` the server SHALL answer, from the index's hints for block references in the requested range, one hint per block reference and block embed: its position is the end of the reference, its label is the hint text and `paddingLeft` is true. The hints SHALL follow unsaved edits of the document and of the document that holds the referenced block. A document the server does not hold SHALL get an empty list.

#### Scenario: Read the capability

- **WHEN** a client reads the `initialize` response
- **THEN** `inlayHintProvider` is true

#### Scenario: A block reference

- **WHEN** a client asks for the inlay hints of `pages/Fruit___Pear.md` in the LSP fixture garden
- **THEN** the answer holds one hint, at the end of `((66f1a2b0-0000-4000-8000-000000000001))` on the line `- Compare with ((66f1a2b0-0000-4000-8000-000000000001)).`, with the label `An apple is red or green.`

#### Scenario: A block embed and a reference without a block

- **WHEN** a client asks for the inlay hints of `pages/Recipes.md`
- **THEN** the answer holds one hint, after `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with the label `Store apart from [[Fruit/Pear]].`, and none for `((66f1a2b0-0000-4000-8000-00000000dead))`

#### Scenario: A requested range

- **WHEN** a client asks for the inlay hints of the lines before the reference in `pages/Fruit___Pear.md`
- **THEN** the answer is an empty list

#### Scenario: The referenced block changes in an unsaved buffer

- **WHEN** a client changes `An apple is red or green.` to `## An apple is gold.` in its buffer of `pages/Fruit___Apple.md` without saving and asks for the inlay hints of `pages/Fruit___Pear.md`
- **THEN** the label is `An apple is gold.`

### Requirement: Neovim shows a block reference's text

The page `lsg/How To/Edit a Garden in Neovim` SHALL show the Neovim setting that turns inlay hints on for the server. `mise run lsp:nvim-check` SHALL apply that setting and fail unless Neovim holds the hint of the referenced block's first line for the block embed in `pages/Recipes.md`.

#### Scenario: A hint in Neovim

- **WHEN** the task opens `pages/Recipes.md` with the documented setting
- **THEN** `vim.lsp.inlay_hint.get()` holds one hint, on the line of `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with the label `Store apart from [[Fruit/Pear]].`
