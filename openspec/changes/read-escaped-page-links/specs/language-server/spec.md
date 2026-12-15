## ADDED Requirements

### Requirement: Read a page link whose name holds an escape

The language server SHALL read a page link whose name holds a backslash escape as a link to the name the parser reads, as Logseq does, with the written text between the brackets as the name's range.

#### Scenario: An escaped underscore
- **WHEN** a block writes `[[¯\_(ツ)_/¯]]` and a page file is titled `¯_(ツ)_/¯`
- **THEN** the link leads to that page, and its namespace parent `¯_(ツ)_` is a link-only page, as the publisher finds it
