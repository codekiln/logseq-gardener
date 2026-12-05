## ADDED Requirements

### Requirement: Answer completion of a block command

For `textDocument/completion` after a `<` that starts the text of a line, after its indent and any `- `, followed by nothing but letters up to the end of the line, the server SHALL answer with Logseq 0.10.15's block commands whose names match the letters, best first, and every command in Logseq's order when no letter follows. Each item SHALL have the kind `Snippet`, the block's first line as `detail`, and a `textEdit` that replaces the `<` and the letters with the block, each line after the first at the indent of the block's text. When the client takes snippets the item SHALL be a snippet with the cursor where Logseq puts it, whose later lines leave out the indent of the cursor's line, with `insertTextMode` `adjustIndentation`; otherwise plain text with `insertTextMode` `asIs`.

#### Scenario: Every command after a bare `<`

- **WHEN** a buffer holds `- <` with the cursor at its end and the client asks for completion
- **THEN** the items start with `Quote`, `Src` and `Query`, and `isIncomplete` is false

#### Scenario: A query block in a nested bullet

- **WHEN** a client that takes no snippets applies the item `Query` in `- Notes` followed by a line of a tab and `- <que`
- **THEN** the item's `detail` is `#+BEGIN_QUERY`, and the second line reads `\t- #+BEGIN_QUERY`, followed by a line of `\t  ` and the line `\t  #+END_QUERY`

#### Scenario: A snippet places the cursor

- **WHEN** a client that takes snippets asks for completion after `<src` on the second line of a block indented by two spaces, after `- <note`, and after `\t- <que`
- **THEN** the item `Src` inserts ```` ```$0 ````, an empty line and ```` ``` ````, the item `Note` inserts `#+BEGIN_NOTE`, a line of two spaces and `$0`, and a line of two spaces and `#+END_NOTE`, and the item `Query` inserts `#+BEGIN_QUERY`, a line of two spaces and `$0`, and a line of two spaces and `#+END_QUERY`

#### Scenario: A `<` inside a line

- **WHEN** a buffer holds `- 3 <q` with the cursor at its end and the client asks for completion
- **THEN** the answer holds no items
