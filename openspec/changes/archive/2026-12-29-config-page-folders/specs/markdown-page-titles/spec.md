## MODIFIED Requirements

### Requirement: Return explicit errors for unsupported inputs

The SDK SHALL return an error carrying the relative path for journal documents, non-normal or non-relative page paths, non-Markdown paths, non-UTF-8 stems, and empty or whitespace-only resulting titles. A page document in any folder of the garden, or at its root, SHALL take its title from the file name as a path beneath `pages/` does; this includes a page beneath `journals/` when `:journals-directory` names another folder, because the document kind, not the path, tells a journal from a page. Title extraction SHALL leave source and syntax unchanged and SHALL perform no filesystem writes.

#### Scenario: Journal requires date configuration
- **WHEN** a journal document is supplied
- **THEN** extraction returns a journal-specific unsupported-input error

#### Scenario: Page outside pages/
- **WHEN** a page document has the path `mise-tasks/microfreak/PARAMETERS.md`
- **THEN** extraction returns `PARAMETERS`

#### Scenario: Page beneath journals/
- **WHEN** a page document has the path `journals/Notes.md`
- **THEN** extraction returns `Notes`

#### Scenario: Empty namespace title is unusable
- **WHEN** TripleLowbar receives `pages/______.md`
- **THEN** extraction returns an empty-title error

#### Scenario: Loaded documents remain unchanged
- **WHEN** page titles are extracted successfully or with errors
- **THEN** the document source, syntax, and relative path retain their original values
