## ADDED Requirements

### Requirement: Plan for turning a block into a page

For a range of one document, the index SHALL plan the change that turns a block into a page: the page's name, the file Logseq would create, whether the page is a journal, the text of the new file and the edits to the document. The range SHALL pick the block whose own lines hold both of its ends. The name SHALL be the block's first line after its heading marks, task marker and priority.

#### Scenario: A block with properties

- **WHEN** a document holds `- Apple cake` with the lines `collapsed:: true` and `type:: recipe` and nested blocks, and the range is a cursor in `Apple cake`
- **THEN** the plan names `Apple cake` with `pages/Apple cake.md`

#### Scenario: A cursor on a property line

- **WHEN** the range is a cursor in `type:: recipe` of the same block
- **THEN** the plan is the same

#### Scenario: A heading with a task marker and a priority

- **WHEN** the block's first line is `- ## TODO [#A] Pear tart`
- **THEN** the plan names `Pear tart` and the first line becomes `- ## TODO [#A] [[Pear tart]]`

### Requirement: The new file's text and the edits of the plan

The new file's text SHALL be the nested blocks with the indentation of the first nested block taken off every line, without a line break at its end. The edits SHALL write the first line's text as a link to the page, remove the block's `collapsed::` line and remove the nested blocks, and SHALL leave the block's other properties.

#### Scenario: Nested blocks under a collapsed block

- **WHEN** `- Apple cake` holds `collapsed:: true`, `type:: recipe` and the nested blocks `- Peel the apples`, with `- with a knife` under it, and `- Bake`
- **THEN** the new file holds `- Peel the apples`, `- with a knife` one level under it and `- Bake`, and the document after the edits holds `- [[Apple cake]]` with `type:: recipe` and no nested block

#### Scenario: Nested blocks indented with spaces

- **WHEN** the block `- Spaces` holds `- one` indented by two spaces and `- two` indented by four
- **THEN** the new file holds `- one` and `- two` indented by two spaces

### Requirement: A first line that is one page link

When the block's first line is one page link after its heading marks, task marker and priority, the plan SHALL name the page inside the link and leave the first line as it is. A name that spells a date SHALL give a journal under its title in `:journal/page-title-format`, with the file of that day's journal.

#### Scenario: A link

- **WHEN** the block `- [[Quince Jam]]` has the nested block `- Stir` and the page `Quince Jam` has no file
- **THEN** the plan names `Quince Jam`, the new file holds `- Stir`, and the only edit removes the nested block

#### Scenario: A date

- **WHEN** the block `- 2026-01-04` has a nested block, no journal of that day has a file and the title format is `MMM do, yyyy`
- **THEN** the plan names the journal `Jan 4th, 2026` with `journals/2026_01_04.md`, and the first line becomes `- [[2026-01-04]]`

### Requirement: Blocks that get no plan

The index SHALL plan nothing for a block without nested blocks, for a range that reaches outside the block's own lines, for a first line that holds no text or holds a tag, a block reference, a macro, emphasis, code, a property or a second link, for a name that a file answers to or that makes no file name, when the index holds a document at the file Logseq would create, and when a nested line with text is indented less than the first nested block.

#### Scenario: No nested blocks

- **WHEN** the range is a cursor in a block that has no nested block
- **THEN** there is no plan

#### Scenario: A page with a file

- **WHEN** the block `- [[Fruit]]` has a nested block and `pages/Fruit.md` exists
- **THEN** there is no plan

#### Scenario: A tag in the first line

- **WHEN** the block `- Read #later` has a nested block
- **THEN** there is no plan

#### Scenario: A selection that reaches into the nested blocks

- **WHEN** the range starts in `Apple cake` and ends in `Peel the apples`
- **THEN** there is no plan

#### Scenario: A buffer at the new file's path

- **WHEN** an unsaved buffer at `pages/Apple cake.md` holds `- text` and the range is a cursor in `Apple cake`
- **THEN** there is no plan

#### Scenario: A nested line indented less than the first

- **WHEN** the block `- Odd` holds `- deeper first` indented by four spaces and then `- then shallower` indented by two
- **THEN** there is no plan
