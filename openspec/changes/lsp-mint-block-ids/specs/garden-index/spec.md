## MODIFIED Requirements

### Requirement: Block candidates

For a block reference, the index SHALL offer each block id that a block writes, with the text of the block Logseq gives the id and the title of its page. When the typed text holds at least three characters, it SHALL also offer each block that writes no id, with its first line and the title of its page, leaving out the block that holds the cursor. A block SHALL match when its text holds every word of the typed text, without regard to letter case. A candidate SHALL insert the id followed by `))`.

#### Scenario: A block by its text

- **WHEN** the typed text after `((` is `pear ripens`
- **THEN** the candidate is the block `A pear ripens after picking.` on the page `Fruit/Pear`, and it inserts that block's id and `))`

#### Scenario: A block without an id

- **WHEN** the typed text after `((` is `cool cellar` and the block `Keeps for months in a cool cellar.` writes no id
- **THEN** a candidate offers that block with a new id, inserts the new id and `))`, and carries the edit that writes the id on the block

#### Scenario: The block being typed

- **WHEN** the typed text after `((` is `apart pear` in the block `- See ((apart pear`
- **THEN** no candidate is the block `See ((apart pear`

#### Scenario: Short typed text

- **WHEN** the typed text after `((` is `co`
- **THEN** every candidate is a block that already writes an id

## ADDED Requirements

### Requirement: New block ids

A new block id SHALL be a lower-case hyphenated UUID whose first eight hex digits are the current Unix time in seconds and whose other digits are random, the form Logseq's `new-block-id` gives. Two ids made by one index SHALL differ.

#### Scenario: The form of a new id

- **WHEN** the index makes a new id at Unix time 1764673200
- **THEN** the id starts with `692ec6b0-` and matches `^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$`

### Requirement: Where a new id goes

The edit that writes a new id SHALL insert one line, `id:: <id>`, indented with the block's own indentation and two spaces. It SHALL go after the last property line that directly follows the block's first line, or after the first line when none follows, and SHALL leave every other character of the file as written.

#### Scenario: A block with properties

- **WHEN** a new id is written on `- Cake\n  type:: recipe\n  serves:: 8\n\t- Step\n`
- **THEN** the text becomes `- Cake\n  type:: recipe\n  serves:: 8\n  id:: <id>\n\t- Step\n`

#### Scenario: A nested block without properties

- **WHEN** a new id is written on the block `\t\t- Store apart` followed by `\t\t\tmore text`
- **THEN** the line `\t\t  id:: <id>` follows `\t\t- Store apart`, before `\t\t\tmore text`

### Requirement: A new id on a block without a title line

When the block's first line opens a fenced code block, a quote (`>`), a table (`|`) or an Org block (`#+`), the edit SHALL insert `id:: <id>` after the bullet's dash and move the first line to a new line with the block's indentation and two spaces, as Logseq does for a block without a title line.

#### Scenario: A block that opens with a quote

- **WHEN** a new id is written on `- > A quote\n  second line\n`
- **THEN** the text becomes `- id:: <id>\n  > A quote\n  second line\n`

#### Scenario: A block that opens with a fenced code block

- **WHEN** a new id is written on a block whose bullet line holds the opening code fence and whose next lines hold the code and the closing fence
- **THEN** `id:: <id>` is on the bullet's line, the opening fence starts the next line, and the lines between the fences are unchanged

### Requirement: Check a block before writing its id

Before it writes a new id, the index SHALL check that a bullet still starts at the block's offset, that its first line is the one the candidate offered, and that it writes no id. It SHALL refuse the write otherwise, naming the file.

#### Scenario: The block changed

- **WHEN** the block's first line is edited after the candidate was offered and before the id is written
- **THEN** the write is refused and the file is unchanged
