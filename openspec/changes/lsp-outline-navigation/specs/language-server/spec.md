## MODIFIED Requirements

### Requirement: Advertised capabilities

The `initialize` response SHALL advertise incremental text document synchronization with open and close notifications, the negotiated position encoding, and the definition, references, hover, folding range, document symbol and workspace symbol providers. It SHALL advertise no document formatting, range formatting or on-type formatting.

#### Scenario: Read the capabilities

- **WHEN** a client reads the `initialize` response
- **THEN** `textDocumentSync` asks for incremental changes, `definitionProvider`, `referencesProvider`, `hoverProvider`, `foldingRangeProvider`, `documentSymbolProvider` and `workspaceSymbolProvider` are true, and no formatting provider is present

## ADDED Requirements

### Requirement: Fold the outline in Neovim

The page `lsg/How To/Edit a Garden in Neovim` SHALL show the Neovim settings that fold a page's outline with the server's folding ranges and close the blocks Logseq shows collapsed when a page opens. `mise run lsp:nvim-check` SHALL apply those settings and fail unless closing the fold at a block's bullet hides that block's children and leaves the next top-level block visible.

#### Scenario: Fold a block in Neovim

- **WHEN** the task opens `pages/Recipes.md` with the documented fold settings and closes the fold on the line `- Apple cake #[[multi word]] #sweet`
- **THEN** the lines of that block's children are inside the closed fold and the line `- Pear tart` is not

### Requirement: Folding ranges

For `textDocument/foldingRange` the server SHALL answer, from the open buffer's text or the indexed file, one range per block whose range spans more than one line, from the bullet's line to the block's last line that is not blank, and one range for page properties that span more than one line. Each range SHALL carry the block's first line as its collapsed text. A document the server has no text for SHALL get an empty list.

#### Scenario: A block with children

- **WHEN** a client asks for folding ranges of `pages/Recipes.md` in the LSP fixture garden
- **THEN** one range starts at the line `- Apple cake #[[multi word]] #sweet` and ends at the line before `- Pear tart`, with the collapsed text `Apple cake #[[multi word]] #sweet`

#### Scenario: A one-line block

- **WHEN** a document holds `- One\n- Two\n`
- **THEN** the answer holds no range

#### Scenario: An unsaved edit

- **WHEN** a client adds a child under a one-line block in its buffer without saving and asks for folding ranges
- **THEN** the answer holds a range for that block

### Requirement: Collapsed blocks as regions

The folding range of a block that writes `collapsed:: true` SHALL have the kind `region`, so a client can close the blocks Logseq shows collapsed. Other folding ranges SHALL have no kind.

#### Scenario: A block Logseq shows collapsed

- **WHEN** a document holds `- Plan\n  collapsed:: true\n\t- Step\n- Open\n\t- Child\n`
- **THEN** the range at `- Plan` has the kind `region` and the range at `- Open` has no kind

### Requirement: Document symbols

For `textDocument/documentSymbol` the server SHALL answer with the document's block tree as nested document symbols. A symbol's name SHALL be the block's first line with a heading's leading `#` marks removed, or `(empty block)` for a block with no text; its range SHALL be the block with its children; its selection range SHALL be the first line. A heading block SHALL have the kind `Namespace` and another block the kind `String`.

#### Scenario: The outline of a page

- **WHEN** a client asks for the document symbols of `pages/Recipes.md`
- **THEN** the top-level symbols are `Apple cake #[[multi word]] #sweet`, `Pear tart` and `Ideas`, and `Peel four [[Malus]] from the cellar.` is a child of the first

#### Scenario: A heading

- **WHEN** a document holds `- ## Plan\n\t- Step\n`
- **THEN** the symbol `Plan` has the kind `Namespace` and the child `Step` has the kind `String`

### Requirement: Workspace symbols

For `workspace/symbol` the server SHALL answer with at most 100 of the index's page search matches for the query, in rank order. Each symbol's name SHALL be the page title, its container name the alias that matched, if any, its kind `File` for a page and `Event` for a journal, and its location the start of the page's file.

#### Scenario: Search by alias

- **WHEN** a client sends `workspace/symbol` with the query `pomme`
- **THEN** the first symbol is `Fruit/Apple` with the container name `Pomme`, located at line 0 of `pages/Fruit___Apple.md`
