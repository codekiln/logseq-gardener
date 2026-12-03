## ADDED Requirements

### Requirement: Plan for adding nested blocks to a page that has a file

When one page or journal with a file, other than the block's own document, answers to the name in a block's first line, by its title or an alias in any letter case, the plan for turning the block into a page SHALL name that page by its title and file and carry the edit that adds the nested blocks to the end of that file. The link SHALL keep the name as the first line writes it. The plan for a page without a file SHALL carry no such edit.

#### Scenario: A title

- **WHEN** the block `- Fruit` has the nested blocks `- Grows on trees`, with `- and bushes` under it, and `pages/Fruit.md` holds `type:: [[Category]]`, an empty line and `- A fruit`
- **THEN** the plan names `Fruit` with `pages/Fruit.md`, the file after the edit holds `- Grows on trees` and `- and bushes` one level under it after `- A fruit`, and the first line becomes `- [[Fruit]]`

#### Scenario: An alias

- **WHEN** the block `- TODO agrume` has a nested block and `pages/Citrus.md` holds `alias:: Agrume`
- **THEN** the plan names `Citrus` with `pages/Citrus.md`, and the first line becomes `- TODO [[agrume]]`

#### Scenario: A journal with a file

- **WHEN** the block `- [[2026-01-04]]` has a nested block, `journals/2026_01_04.md` exists and the title format is `MMM do, yyyy`
- **THEN** the plan names the journal `Jan 4th, 2026` with `journals/2026_01_04.md`, and the only edit to the block's document removes the nested block

#### Scenario: A buffer at the page's path

- **WHEN** an unsaved buffer at `pages/Apple cake.md` holds `- text` and the range is a cursor in `Apple cake`, a block with nested blocks
- **THEN** the plan carries an edit at the end of that buffer's text

### Requirement: Where the nested blocks go in a page that has a file

The edit to the page's file SHALL insert the nested blocks at the end of the file, with the first of them at the top level, after a line break when the file's last line has none and after an empty line when the file holds only properties. The file SHALL keep or lack the line break at its end as before. An empty bullet at the top level that ends the file SHALL give its place to the nested blocks.

#### Scenario: A page that ends with an empty bullet

- **WHEN** `pages/Empty.md` holds `- Kept` and then `-`, and the block `- Empty` has the nested block `- First block`
- **THEN** the file after the edit holds `- Kept` and then `- First block`

#### Scenario: A page that holds only properties

- **WHEN** `pages/Bare.md` holds `type:: [[Category]]` and the block `- Bare` has the nested block `- After the properties`
- **THEN** the file after the edit holds `type:: [[Category]]`, an empty line and `- After the properties`

#### Scenario: A page without a line break at its end

- **WHEN** `pages/No line break.md` holds `- Last` with no line break after it and the block `- No line break` has the nested block `- At the end`
- **THEN** the file after the edit holds `- Last`, a line break and `- At the end` with no line break after it

### Requirement: Blocks without a plan

The index SHALL plan nothing for a block without nested blocks, for a range that reaches outside the block's own lines, for a first line that holds no text or other markup than one page link, for a name that several files answer to, that leads to the block's own document or that makes no file name, when a document of another name is at the file Logseq would create, and when a nested line with text is indented less than the first nested block.

#### Scenario: No nested blocks

- **WHEN** the range is a cursor in a block that has no nested block
- **THEN** there is no plan

#### Scenario: The block's own page

- **WHEN** the block `- Notes` in `pages/Notes.md` has a nested block
- **THEN** there is no plan

#### Scenario: A name that two pages answer to

- **WHEN** `pages/One.md` and `pages/Two.md` both hold `alias:: Twin` and the block `- Twin` has a nested block
- **THEN** there is no plan

#### Scenario: A tag in the first line

- **WHEN** the block `- Read #later` has a nested block
- **THEN** there is no plan

#### Scenario: A selection that reaches into the nested blocks

- **WHEN** the range starts in `Apple cake` and ends in `Peel the apples`
- **THEN** there is no plan

#### Scenario: A nested line indented less than the first

- **WHEN** the block `- Odd` holds `- deeper first` indented by four spaces and then `- then shallower` indented by two
- **THEN** there is no plan

## REMOVED Requirements

### Requirement: Blocks that get no plan

**Reason**: A name that a file answers to now gets a plan that adds the nested blocks to that file, so the scenarios `A page with a file` and `A buffer at the new file's path` no longer hold.

**Migration**: `Blocks without a plan` lists the blocks that get no plan.
