## MODIFIED Requirements

### Requirement: Run the namespace hierarchy journey

`mise run lsp:journeys <garden>` SHALL also sample namespaces that have pages under them and that the garden's latest journals link, or whose pages they link. For each one it SHALL write a link to the namespace in today's journal, hover the link and check that the hover shows `Hierarchy`, the first page under the namespace and, when one is among the rows the hover lists, a page that only links name; then type the namespace and a slash, find the first page among the first ten completion items, and go to its definition. When the garden sets `:lsg/hierarchy-rows :with-files`, the journey SHALL sample only namespaces with a page with a file under them, SHALL expect the hover to list the first of those pages, labelled by its path below the namespace, and SHALL NOT expect a page that only links name. The report SHALL name the setting.

#### Scenario: The fixture garden
- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`, whose journal links `[[fruit/apple]]`
- **THEN** the journey samples `fruit`, every step passes, and the task exits 0

#### Scenario: A journal that links no namespace
- **WHEN** no name the latest journals link has pages under it or under one of its namespace parents
- **THEN** the journey has no results, and `--check` exits 1, as for a journey with no names

#### Scenario: A garden that lists only pages with a file
- **WHEN** a garden sets `:lsg/hierarchy-rows :with-files` and its journals link `Person/Andrew Huberman`, whose first row in Logseq is `book`, a level no file holds, and whose first page with a file is `Person/Andrew Huberman/Book/26/Protocols`
- **THEN** the journey expects the hover to list `Book/26/Protocols`, and the completion step still looks for `Person/Andrew Huberman/book`
