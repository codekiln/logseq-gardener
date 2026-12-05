## ADDED Requirements

### Requirement: Answer completion of a slash command

For `textDocument/completion` after a `/` that starts the text of a line or follows white space, followed by nothing but letters up to the cursor, the server SHALL answer with Logseq 0.10.15's `/` commands that write text whose names match the letters, best first, and every one in Logseq's order when no letter follows. Each item SHALL have the kind `Snippet`, the written text as `detail`, and a `textEdit` that replaces the `/`, the letters and the rest of the word after the cursor. `Today`, `Tomorrow` and `Yesterday` SHALL write a link to that day's journal by the local date, and `Current time` the local time as `HH:MM`. When the client takes snippets, an item whose text has a place for the cursor SHALL be a snippet with the cursor there.

#### Scenario: Every command after a bare `/`

- **WHEN** a buffer holds `- /` with the cursor at its end and the client asks for completion
- **THEN** the items start with `Page reference` and `Page embed`, and `isIncomplete` is false

#### Scenario: Underline inside a line

- **WHEN** a client that takes no snippets applies the item `Underline` in `- see /under more` with the cursor after `/under`
- **THEN** the item's `detail` is `<ins></ins>`, and the line reads `- see <ins></ins> more`

#### Scenario: Today's journal

- **WHEN** a buffer holds `- /tod` with the cursor at its end and the client asks for completion
- **THEN** the item `Today` writes `[[`, the title of today's journal in the garden's format and `]]`

#### Scenario: A snippet places the cursor

- **WHEN** a client that takes snippets asks for completion after `- /query`
- **THEN** the item `Query` inserts the snippet `{{query $0\}\}`

#### Scenario: A `/` inside a word or a link

- **WHEN** a buffer holds `- and/or` or `- [[Fruit/Pe` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no `/` command
