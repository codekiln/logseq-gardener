## ADDED Requirements

### Requirement: Write the default journal template into today's new journal

When `logseq/config.edn` sets `:default-templates {:journals "<name>"}`, `lsg.openJournal` on today, when today's journal has no file or holds only white space, SHALL send one `workspace/applyEdit` before `window/showDocument`. The edit SHALL create a missing file with `ignoreIfExists` and write the blocks `/Template` writes for the template `<name>`, with `<% current page %>` naming the journal. The answer's `template` SHALL name the template, or be `null` when no edit was sent.

#### Scenario: Today's new journal

- **GIVEN** the setting names `Daily`, whose block writes `template-including-parent:: false` and the child `\t- Notes for <% current page %>`
- **WHEN** a client runs `lsg.openJournal` with `today` and applies the edit
- **THEN** the answer holds `template` `Daily`, and the journal reads `- Notes for [[<today's title>]]`

#### Scenario: Another day or a journal with text

- **GIVEN** the setting names `Daily`
- **WHEN** a client runs `lsg.openJournal` with `tomorrow`, or with `today` while today's buffer holds a block
- **THEN** the answer holds `template` `null` and the server sends no `workspace/applyEdit`

#### Scenario: A setting that names no template

- **GIVEN** the setting names `daily` and the only template writes `template:: Daily`
- **WHEN** a client runs `lsg.openJournal` with `today`
- **THEN** the answer holds `template` `null`
