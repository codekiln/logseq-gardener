## ADDED Requirements

### Requirement: Run the namespace hierarchy journey

`mise run lsp:journeys <garden>` SHALL also sample namespaces that have pages under them and that the garden's latest journals link, or whose pages they link. For each one it SHALL write a link to the namespace in today's journal, hover the link and check that the hover shows `Hierarchy`, the first page under the namespace and, when one is among the rows the hover lists, a page that only links name; then type the namespace and a slash, find the first page among the first ten completion items, and go to its definition.

#### Scenario: The fixture garden
- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`, whose journal links `[[fruit/apple]]`
- **THEN** the journey samples `fruit`, every step passes, and the task exits 0

#### Scenario: A journal that links no namespace
- **WHEN** no name the latest journals link has pages under it or under one of its namespace parents
- **THEN** the journey has no results, and `--check` exits 1, as for a journey with no names
