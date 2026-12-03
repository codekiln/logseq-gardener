## ADDED Requirements

### Requirement: Inlay hints for the time a task ran

For `textDocument/inlayHint` the server SHALL also answer one hint for each clock summary the index gives for the requested range: its position is the end of the block's first line, its label is the total, its tooltip is the summary's `CLOCK:` lines joined by line breaks, and `paddingLeft` is true. The hints SHALL be in source order, and a block reference's hint SHALL come before a summary at the same position. The summaries SHALL follow unsaved edits of the document.

#### Scenario: A finished task

- **WHEN** a page reads `- DONE Prune the pear tree ((66f1a2b0-0000-4000-8000-000000000001))` with finished lines of 30 and 50 minutes, then `- DOING Rake leaves` with a finished line of 10 minutes and an open line
- **THEN** the answer holds the hint `An apple is red or green.` and then the hint `1h20m`, both at the end of the first line, and no hint for `- DOING Rake leaves`

#### Scenario: The task is done in an unsaved buffer

- **WHEN** the client changes `- DOING Rake` to `- DONE Rake` in its buffer without saving
- **THEN** the labels are `An apple is red or green.`, `1h20m` and `10m`

#### Scenario: A garden that tracks no time

- **WHEN** `logseq/config.edn` sets `:feature/enable-timetracking? false`
- **THEN** the answer holds only the block reference's hint
