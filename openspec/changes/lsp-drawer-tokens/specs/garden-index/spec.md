## ADDED Requirements

### Requirement: Drawer lines among the syntax tokens

`IndexedDocument::syntax_tokens` SHALL add one `Drawer` token for each line of each drawer the parser reads, from the `:NAME:` line through `:END:`, that holds more than white space. Each token SHALL run from the line's first character that is not white space to its last, and SHALL take the place of the tokens inside that line. A `:NAME:` line with no `:END:` after it SHALL add no `Drawer` token.

#### Scenario: A logbook under a finished task

- **WHEN** `pages/Notes.md` writes `- DONE Pick [[Pear]]`, then `  :LOGBOOK:`, a `  CLOCK: …` line and `  :END:`
- **THEN** `:LOGBOOK:`, the `CLOCK:` line and `:END:` are `Drawer` tokens, and `[[Pear]]` on the first line keeps its `Page` token

#### Scenario: A link inside a drawer

- **WHEN** a nested block writes `:notes:`, `see [[Pear]]`, a blank line and `:END:` under its first line
- **THEN** `:notes:`, `see [[Pear]]` and `:END:` are `Drawer` tokens, the blank line has none, and `[[Pear]]` has no `Page` token of its own

#### Scenario: A drawer that is never closed

- **WHEN** a block's first line is `:LOGBOOK:` and no `:END:` line follows
- **THEN** the block adds no `Drawer` token
