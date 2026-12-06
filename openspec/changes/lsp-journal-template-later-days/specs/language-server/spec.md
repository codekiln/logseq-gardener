## RENAMED Requirements

- FROM: `### Requirement: Write the default journal template into today's new journal`
- TO: `### Requirement: Write the default journal template into a new journal of today or a later day`

## MODIFIED Requirements

### Requirement: Write the default journal template into a new journal of today or a later day

When `:default-templates {:journals "<name>"}` is set, `lsg.openJournal` on today or a later day, while that journal has no file or only white space, SHALL send one `workspace/applyEdit` before `window/showDocument`. It SHALL create a missing file with `ignoreIfExists` and write the blocks `/Template` writes for `<name>`, `<% current page %>` naming the journal. The answer's `template` SHALL name the template, or be `null` when no edit was sent.

#### Scenario: Today's new journal

- **GIVEN** the setting names `Daily`, whose block writes `template-including-parent:: false` and the child `\t- Notes for <% current page %>`
- **WHEN** a client runs `lsg.openJournal` with `today` and applies the edit
- **THEN** the answer holds `template` `Daily`, and the journal reads `- Notes for [[<today's title>]]`

#### Scenario: Another day or a journal with text

- **GIVEN** the setting names `Daily`
- **WHEN** a client runs `lsg.openJournal` with `yesterday`, or with `today` while today's buffer holds a block
- **THEN** the answer holds `template` `null` and the server sends no `workspace/applyEdit`

#### Scenario: A setting that names no template

- **GIVEN** the setting names `daily` and the only template writes `template:: Daily`
- **WHEN** a client runs `lsg.openJournal` with `today`
- **THEN** the answer holds `template` `null`

#### Scenario: Tomorrow's new journal

- **GIVEN** the setting names `Daily`
- **WHEN** a client runs `lsg.openJournal` with `tomorrow` and applies the edit
- **THEN** the answer holds `template` `Daily`, and the journal reads `- Notes for [[<tomorrow's title>]]`

### Requirement: The action's edit creates the file with one empty bullet

Each action SHALL carry a workspace edit with two document changes in this order: a `create` of the file Logseq would create, with `ignoreIfExists` true and `overwrite` false, and a text edit with a null version that inserts `-` at the start of that file. For a journal of today or a later day in a garden whose `:default-templates {:journals "<name>"}` names a template, the text edit SHALL insert the blocks `lsg.openJournal` writes for that journal in place of `-`. The server SHALL write no file.

#### Scenario: Apply the edit

- **WHEN** a client applies the edit of `Create the page Fruit/Quince` and reports the new file
- **THEN** `pages/Fruit___Quince.md` holds `-`, and a second request on the same link answers with no action

#### Scenario: An empty file at the path

- **WHEN** `pages/Fruit___Quince.md` exists and is empty, and a client applies the edit
- **THEN** the file holds `-`

#### Scenario: A later day's journal in a garden with a journal template

- **GIVEN** the setting names `Daily`, whose child block writes `\t- Notes for <% current page %>`
- **WHEN** a client applies the edit of `Create the journal Jan 4th, 2999`
- **THEN** `journals/2999_01_04.md` holds `- Notes for [[Jan 4th, 2999]]` and the template's other blocks

#### Scenario: An earlier day's journal in a garden with a journal template

- **GIVEN** the setting names `Daily`
- **WHEN** a client applies the edit of `Create the journal Jan 4th, 2026`
- **THEN** `journals/2026_01_04.md` holds `-`
