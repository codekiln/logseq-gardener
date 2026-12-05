## ADDED Requirements

### Requirement: Answer completion of the slash command that numbers a block's children

After a `/`, the server SHALL offer `Number children` after `Number list`, in Logseq 0.10.15's order, on a block that has child blocks. A chosen command SHALL replace the typed command with nothing and edit each child one level down with `additionalTextEdits`. When no child's `logseq.order-list-type` property has the value `number`, each child SHALL get the value `number`, written as `Number list` writes it. When any child has the value `number`, each child's line of that key SHALL be removed. The command SHALL be left out on a block without children.

#### Scenario: Children without the property

- **WHEN** a client applies the item `Number children` with its additional edits in `- steps /num` above the nested blocks `\t- one` and `\t- two`
- **THEN** the buffer reads `- steps `, `\t- one`, `\t  logseq.order-list-type:: number`, `\t- two` and `\t  logseq.order-list-type:: number`

#### Scenario: A numbered child

- **WHEN** a client applies the item `Number children` in `- steps /num` above `\t- one` with `\t  logseq.order-list-type:: number` and `\t- two`
- **THEN** the buffer reads `- steps `, `\t- one` and `\t- two`

#### Scenario: A grandchild

- **WHEN** a client applies the item `Number children` in `- steps /num` above `\t- one` and its nested block `\t\t- deep`
- **THEN** `\t- one` gets the property line, and `\t\t- deep` stays as it was

#### Scenario: A block without children

- **WHEN** a buffer holds `- steps /num` followed by `- next` with the cursor after `/num` and the client asks for completion
- **THEN** the answer holds no item `Number children`
