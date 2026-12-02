## ADDED Requirements

### Requirement: Reference to the block at an offset

For an offset of one document, the index SHALL give the reference to the block that holds it: the last bullet whose line starts at or before the offset. For a block that writes an id, the reference SHALL hold that id and no edit. For a block that writes none, it SHALL hold a new block id and the line that writes it, placed as the requirements "Where a new id goes" and "A new id on a block without a title line" say. The reference SHALL give the texts `((id))` and `{{embed ((id))}}`.

#### Scenario: A block that writes an id

- **WHEN** a document holds `- Red and round` followed by `  id:: 66f1a2b0-0000-4000-8000-000000000001`, and the offset is in either line
- **THEN** the reference holds that id, no edit, and the text `((66f1a2b0-0000-4000-8000-000000000001))`

#### Scenario: A block without an id

- **WHEN** a document holds `- Cake`, `  serves:: 8` and a child bullet, and the offset is in `Cake`
- **THEN** the reference holds a new id and an edit that inserts `  id:: <id>` after `  serves:: 8`

#### Scenario: A later line of a nested block

- **WHEN** the offset is in the second line of the block `\t- Step one`
- **THEN** the edit inserts `\t  id:: <id>` after the line `\t- Step one`

### Requirement: Offsets without a block reference

The index SHALL refuse, with the reason, an offset before the document's first bullet, a path it holds no document for, a block whose id Logseq keeps on another block that writes the same id, and a block whose `id::` line holds no UUID.

#### Scenario: The page properties

- **WHEN** the offset is in the page properties above the first bullet
- **THEN** the index answers that the offset is in no block

#### Scenario: An id another block keeps

- **WHEN** two blocks write one id and the offset is in the block Logseq reads second
- **THEN** the index refuses and names the id
