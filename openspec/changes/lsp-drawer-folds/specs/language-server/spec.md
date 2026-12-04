## ADDED Requirements

### Requirement: Folding ranges for drawers

For `textDocument/foldingRange` the server SHALL also answer one range per drawer, such as `:LOGBOOK:` … `:END:`, that spans more than one line, from the drawer's opening line to its `:END:` line, with the opening line without its indentation as the collapsed text. The ranges SHALL be in order of their start lines.

#### Scenario: A task's logbook

- **WHEN** a document holds `- TODO Pick [[Pear]]` with a `:LOGBOOK:` drawer of one `CLOCK:` line, and a client asks for folding ranges
- **THEN** one range starts at the block's bullet and ends at `:END:`, and another starts at `:LOGBOOK:` and ends at `:END:` with the collapsed text `:LOGBOOK:`

#### Scenario: A drawer in a nested block

- **WHEN** a nested block holds a `:notes:` drawer
- **THEN** a range starts at `:notes:` and ends at that drawer's `:END:`, after the ranges of the blocks that hold it

## MODIFIED Requirements

### Requirement: Collapsed blocks as regions

The folding range of a block that writes `collapsed:: true` SHALL have the kind `region`, and so SHALL the folding range of each drawer, so a client can close what Logseq shows collapsed. Other folding ranges SHALL have no kind.

#### Scenario: A block Logseq shows collapsed

- **WHEN** a document holds `- Plan\n  collapsed:: true\n\t- Step\n- Open\n\t- Child\n`
- **THEN** the range at `- Plan` has the kind `region` and the range at `- Open` has no kind

#### Scenario: A drawer Logseq shows folded

- **WHEN** a document holds a block with a `:LOGBOOK:` drawer
- **THEN** the drawer's range has the kind `region` and the block's range has no kind
