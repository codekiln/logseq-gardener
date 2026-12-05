## REMOVED Requirements

### Requirement: Answer completion of a slash command

**Reason**: The `/` commands now include commands that change the block, and the context accepts digits, as in `/h2`. The requirement's text is longer than a modified requirement may be, so it is replaced by two shorter requirements.

**Migration**: See "Answer completion of a slash command that writes text" and "Answer completion of a slash command that changes the block".

## ADDED Requirements

### Requirement: Answer completion of a slash command that writes text

For `textDocument/completion` after a `/` that starts a line's text or follows white space, followed by a letter and then letters and digits up to the cursor, the server SHALL offer Logseq 0.10.15's `/` commands whose names match, best first, or all in Logseq's order when nothing follows. A command that writes text SHALL be a `Snippet` item with that text as `detail`, replacing the `/`, the typed text and the rest of the word, with the cursor where Logseq puts it when the client takes snippets.

#### Scenario: Every command after a bare `/`

- **WHEN** a buffer holds `- /` with the cursor at its end and the client asks for completion
- **THEN** the items start with `Page reference` and `Page embed`, and `isIncomplete` is false

#### Scenario: Underline inside a line

- **WHEN** a client that takes no snippets applies the item `Underline` in `- see /under more` with the cursor after `/under`
- **THEN** the item's `detail` is `<ins></ins>`, and the line reads `- see <ins></ins> more`

#### Scenario: Today's journal

- **WHEN** a buffer holds `- /toda` with the cursor at its end and the client asks for completion
- **THEN** the item `Today` writes `[[`, the title of today's journal in the garden's format and `]]`

#### Scenario: The current time

- **WHEN** a buffer holds `- /curr` with the cursor at its end and the client asks for completion
- **THEN** the item `Current time` writes the local time as `HH:MM`

#### Scenario: A snippet places the cursor

- **WHEN** a client that takes snippets asks for completion after `- /query`
- **THEN** the item `Query` inserts the snippet `{{query $0\}\}`

#### Scenario: A `/` inside a word or a link

- **WHEN** a buffer holds `- and/or` or `- [[Fruit/Pe` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no `/` command

### Requirement: Answer completion of a slash command that changes the block

The `/` commands `h1` to `h6`, the task markers `LATER`, `NOW`, `TODO`, `DOING`, `DONE`, `WAITING` and `CANCELED`, and the priorities `A`, `B` and `C` SHALL replace the typed command with nothing and change the first line of the block that holds it with `additionalTextEdits`, as Logseq does. On a first line with nothing else, the item SHALL write the change in the command's place. A marker or a priority SHALL be left out where the first line holds no text to mark.

#### Scenario: A task marker

- **WHEN** a client applies the item `TODO` with its additional edits in `- buy pears /todo`
- **THEN** the item's `detail` is `TODO`, and the line reads `- TODO buy pears `

#### Scenario: A priority after the marker

- **WHEN** a client applies the item `A` with its additional edits in `- TODO buy pears /a`
- **THEN** the line reads `- TODO [#A] buy pears `

#### Scenario: A heading from a later line of the block

- **WHEN** a client applies the item `h2` with its additional edits after `/h2` on the second line of a block whose first line is `- Pears`
- **THEN** the first line reads `- ## Pears`

#### Scenario: An empty block

- **WHEN** a client applies the item `DONE` in `- /done`
- **THEN** the line reads `- DONE `

#### Scenario: A first line that is a property

- **WHEN** a buffer holds `- id:: 1` and then `  /todo` with the cursor at its end, and the client asks for completion
- **THEN** the answer holds no item `TODO`

#### Scenario: The markers of the garden's workflow come first

- **WHEN** the garden's `logseq/config.edn` sets `:preferred-workflow :todo` and a buffer holds `- /`
- **THEN** the markers in the answer start with `TODO` and `DOING`, then `LATER` and `NOW`
