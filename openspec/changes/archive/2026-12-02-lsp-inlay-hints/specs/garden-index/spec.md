## ADDED Requirements

### Requirement: Hints for block references

For a range of one document, the index SHALL list each block reference and block embed that ends inside the range, in source order, with the offset after its last character, the id it writes and the hint text of the block Logseq gives that id. A reference to an id that no block writes, or to a block without text, SHALL be left out. A document the index does not hold SHALL give an empty list.

#### Scenario: A reference and an embed

- **WHEN** a document holds `- See ((66f1a2b0-0000-4000-8000-000000000001))` and `- {{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, and the blocks with those ids read `Red and round` and `Ate an [[fruit/apple]]`
- **THEN** the list holds `Red and round` at the offset after `))` and `Ate an [[fruit/apple]]` at the offset after `}}`

#### Scenario: A range

- **WHEN** the range ends one character before the end of a reference
- **THEN** the list leaves that reference out

#### Scenario: A reference without a block

- **WHEN** a document holds `((66f1a2b0-0000-4000-8000-00000000dead))` and no block writes that id
- **THEN** the list holds no hint for it

### Requirement: Hint text of a block

The hint text of a block SHALL be its first line that holds text, without indentation, the dash and the properties Logseq hides, with a heading's leading `#` marks removed. A line longer than 60 characters SHALL be cut after 60 characters and end with `…`.

#### Scenario: A heading

- **WHEN** the referenced block reads `## Plan for é`
- **THEN** the hint text is `Plan for é`

#### Scenario: A long line

- **WHEN** the referenced block's first line holds 150 characters
- **THEN** the hint text is its first 60 characters followed by `…`
