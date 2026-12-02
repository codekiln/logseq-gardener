## ADDED Requirements

### Requirement: Block tree of a document

The index SHALL list the blocks of one document as a tree in source order. Each block SHALL carry its range from the bullet to its last line that is not blank, the end of its children, its first line without indentation and dash, its heading level and whether it writes `collapsed:: true`. A block's children SHALL be the blocks whose bullets the parser nests under it. The page properties before the first bullet SHALL be reported as a separate range.

#### Scenario: A nested outline

- **WHEN** a document holds `- Setup\n\t- Install\n\t\t- Fetch\n- Use\n`
- **THEN** the tree holds `Setup` with the child `Install`, which has the child `Fetch`, and then `Use`, and the range of `Setup` ends at the end of the line `Fetch`

#### Scenario: A line that looks like a bullet inside a code block

- **WHEN** a block holds a fenced code block whose lines include `- not a block`
- **THEN** the tree has no block named `not a block`, and the code block's lines fall inside the range of the block that holds them

#### Scenario: A heading and a collapsed block

- **WHEN** a document holds `- ## Plan\n  collapsed:: true\n\t- Step\n`
- **THEN** the block `## Plan` has heading level 2 and is collapsed

#### Scenario: Page properties

- **WHEN** a document starts with `alias:: A\ntags:: B\n\n- First\n`
- **THEN** the page properties range covers the two property lines and the tree's first block is `First`

### Requirement: Search pages by name

For typed text, the index SHALL rank the pages and journals that have a file by title and alias, in the same groups and order as page name candidates. Each match SHALL name its page, its file and the alias that matched, if any, and a page SHALL appear once, under its best-ranked name. Empty typed text SHALL list the pages in title order. The caller SHALL set the most matches returned.

#### Scenario: A match by alias

- **WHEN** the typed text is `pomme` in the LSP fixture garden
- **THEN** the first match is `Fruit/Apple` in `pages/Fruit___Apple.md`, matched by the alias `Pomme`

#### Scenario: A journal

- **WHEN** the typed text is `jan 2` and the journal title format is `MMM do, yyyy`
- **THEN** the matches include `Jan 2nd, 2026` in `journals/2026_01_02.md`
