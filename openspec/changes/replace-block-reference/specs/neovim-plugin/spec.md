## ADDED Requirements

### Requirement: Replace the block reference under the cursor

In a Logseq graph buffer, `<localleader>rt` and `:Lsg replace text` SHALL apply the server's `Replace with text` action on the cursor, and `<localleader>re` and `:Lsg replace embed` SHALL apply `Replace with embed`. which-key SHALL name `<localleader>r` `replace`. When the server offers no such action, the plugin SHALL change nothing and say `No block reference under the cursor`. `:Lsg replace` SHALL complete `text` and `embed`. The `\l` menu SHALL show `\rt` and `\re` beside the two actions.

#### Scenario: Replace a reference with the block's text

- **WHEN** the cursor is on `((66f1a2b0-0000-4000-8000-000000000001))` in `- Compare ((66f1a2b0-0000-4000-8000-000000000001)) here` and the user presses `\rt`
- **THEN** the line reads `- Compare An apple is red or green. here`

#### Scenario: Replace a reference with an embed

- **WHEN** the cursor is on the same reference and the user presses `\re`
- **THEN** the line reads `- Compare {{embed ((66f1a2b0-0000-4000-8000-000000000001))}} here`

#### Scenario: Plain text

- **WHEN** the cursor is on plain text and the user presses `\rt`
- **THEN** the buffer is unchanged and the plugin says `No block reference under the cursor`
