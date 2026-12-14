## ADDED Requirements

### Requirement: Show a page without a file in completion

A completion item for a page that only links, tags or page-valued property values name SHALL have the kind File and the detail `linked, no file yet`. A link an open buffer writes SHALL count from the next completion request.

#### Scenario: A link-only page

- **WHEN** a client asks for completion after `- [[Quin` in the fixture garden
- **THEN** the only item is `Fruit/Quince`, with kind File, detail `linked, no file yet` and the edit `Fruit/Quince]]`

#### Scenario: A link in the unsaved buffer

- **WHEN** a buffer holds `- [[Brand New Thing]]` and a second line `- [[Brand`, and a client asks for completion at the end of the second line
- **THEN** the only item is `Brand New Thing`
