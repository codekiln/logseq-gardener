## ADDED Requirements

### Requirement: Block journey types bracket-joined words apart

The words that `mise run lsp:replay` and `mise run lsp:journeys` type for a block SHALL split where one bracketed group meets the next before the brackets are removed, because a person types `[CTRL][2]` as `CTRL 2`. Logseq 0.10.15's `((` menu, read headless, shows nothing for `Widen Grid CTRL2` and shows the block `Widen Grid [CTRL][2] [CMD][2]` for `Widen Grid CTRL 2`.

#### Scenario: A block with bracketed key names

- **WHEN** the journey samples the block `Widen Grid [CTRL][2] [CMD][2]`
- **THEN** it types `Widen Grid CTRL 2 CMD 2`, one word at a time, and the menu lists the block
