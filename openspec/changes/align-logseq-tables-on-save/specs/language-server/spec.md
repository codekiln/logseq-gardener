## MODIFIED Requirements

### Requirement: Advertised capabilities

The `initialize` response SHALL advertise incremental text document synchronization with open and close notifications, the negotiated position encoding, and the definition, references, hover, folding range, document symbol, workspace symbol, document formatting and range formatting providers. It SHALL advertise no on-type formatting.

#### Scenario: Read the capabilities

- **WHEN** a client reads the `initialize` response
- **THEN** `textDocumentSync` asks for incremental changes, `definitionProvider`, `referencesProvider`, `hoverProvider`, `foldingRangeProvider`, `documentSymbolProvider`, `workspaceSymbolProvider`, `documentFormattingProvider` and `documentRangeFormattingProvider` are true, and no on-type formatting provider is present

## ADDED Requirements

### Requirement: Format a page

The server SHALL answer `textDocument/formatting` with the edits of the SDK's `format` module for the document's current text, in the negotiated position encoding, and with an empty list when nothing changes. It SHALL answer `textDocument/rangeFormatting` with the edits for each table that has a line in the range. The server SHALL ignore the request's formatting options, such as `tabSize` and `insertSpaces`, because a Logseq page keeps the indentation it was written with.

#### Scenario: Format an open page

- **WHEN** a client opens a page holding a ragged table inside a bullet and sends `textDocument/formatting` with `insertSpaces: true`
- **THEN** the server answers with one edit that replaces the table's lines with the aligned table, and the bullet's tab stays

#### Scenario: Format a range

- **WHEN** a page holds two ragged tables and the client sends `textDocument/rangeFormatting` for a range inside the second
- **THEN** the server answers with one edit, for the second table
