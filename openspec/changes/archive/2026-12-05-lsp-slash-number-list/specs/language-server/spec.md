## ADDED Requirements

### Requirement: Answer completion of the slash command that numbers a block

After a `/`, the server SHALL offer `Number list` after `Current time`, in Logseq 0.10.15's order. A chosen command SHALL replace the typed command with nothing. On a block whose property lines hold no `logseq.order-list-type` key, it SHALL write `logseq.order-list-type:: number` after the last of them, or after the block's first line, two spaces past the bullet. A line of that key with the value `number` SHALL be removed, and one with another value SHALL get `number`. The command SHALL be left out on a block whose first line has no text.

#### Scenario: A block without the property

- **WHEN** a client applies the item `Number list` with its additional edits in `- step one /num` followed by `  id:: 1`
- **THEN** the buffer reads `- step one `, `  id:: 1` and then `  logseq.order-list-type:: number`

#### Scenario: A numbered block

- **WHEN** a client applies the item `Number list` in `- step one /num` followed by `  logseq.order-list-type:: number`
- **THEN** the buffer reads `- step one ` and the property line is gone

#### Scenario: A nested block

- **WHEN** a client applies the item `Number list` in `- step one /num` above a nested block that has its own `logseq.order-list-type:: number` line
- **THEN** the new line goes after `- step one`, and the nested block's line stays as it was

#### Scenario: An empty block

- **WHEN** a buffer holds `- /num` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no item `Number list`
