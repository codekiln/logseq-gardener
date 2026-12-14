## ADDED Requirements

### Requirement: The language server and the publisher agree on link-only pages

For a garden that publishes every file, the pages the language server's index finds that no file answers to SHALL be the reference-only pages the SDK returns for the publication, by key.

#### Scenario: The fixture garden

- **WHEN** a test loads `tests/fixtures/lsp-garden` into the index and finds the reference-only pages of all its documents
- **THEN** both lists hold the same keys, among them `fruit/quince` and `sweet`
