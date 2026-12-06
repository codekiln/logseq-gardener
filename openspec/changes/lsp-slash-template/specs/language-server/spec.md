## ADDED Requirements

### Requirement: Answer completion of the garden's templates after a slash

After a `/`, when it has the buffer's text, the server SHALL offer one item `Template: <name>` for each block of the garden that writes `template:: <name>`, after `Underline`, sorted by name and one per name in any case.

#### Scenario: A template follows Underline

- **GIVEN** a page holds a block that writes `template:: Weekly`
- **WHEN** a client asks for completion in `- /`
- **THEN** the item after `Underline` is `Template: Weekly`

#### Scenario: Templates need the buffer's text

- **WHEN** the server lacks the buffer's text
- **THEN** the answer holds no `Template:` item

### Requirement: Write a chosen template's blocks as Logseq does

A chosen `Template:` item SHALL remove the typed command and write the template block and its children, or only the children when the block writes `template-including-parent:: false`, without their `template::`, `template-including-parent::` and `id::` lines, and with the dynamic variables `<% today %>`, `<% yesterday %>`, `<% tomorrow %>`, `<% time %>` and `<% current page %>` replaced.

#### Scenario: A template's properties and variables

- **GIVEN** a page holds `- Weekly review`, `  template:: Weekly` and the child `\t- Notes for <% current page %>`
- **WHEN** a client applies the item `Template: Weekly` in `- /week` on the page `Draft`
- **THEN** the buffer reads `- Weekly review` and `\t- Notes for [[Draft]]`

#### Scenario: A template that leaves out its parent

- **GIVEN** a template block writes `template-including-parent:: false`
- **WHEN** a client applies its item
- **THEN** the buffer holds the template's children and not the template block

### Requirement: Place a chosen template's blocks as Logseq does

The blocks of a chosen `Template:` item SHALL take the place of a block that holds nothing but the typed command, go first among the children of a block with children, and go after the block otherwise.

#### Scenario: A template under a block with children

- **WHEN** a client applies the item `Template: Weekly` in `- pears /week` followed by `\t- pips`
- **THEN** the template's blocks are the first children of `- pears`, before `\t- pips`

#### Scenario: A template after a block with text

- **WHEN** a client applies the item `Template: Weekly` in `- pears /week` followed by `- plums`
- **THEN** the template's blocks follow `- pears` at its level, before `- plums`
