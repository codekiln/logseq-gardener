## ADDED Requirements

### Requirement: Send today's journal template with the Journals view

When `:default-templates {:journals "<name>"}` names a template and today's journal has no file or only white space, `lsg.recentJournals` SHALL give today's journal a `template` holding the template's `name` and the `text` that `lsg.openJournal` writes into the journal, `<% current page %>` naming the journal. Every other journal SHALL have `template` `null`. A journal before today SHALL always have `null`, as Logseq 0.10.15's [`create-today-journal!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/page.cljs#L823-L850) writes the template into today's journal only, when its file is missing or blank. The server SHALL write no file and send no edit for it.

This requirement keeps the journals the view shows, which the existing journal requirements decide, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Today's journal has no file

- **GIVEN** the setting names `Daily`, whose block writes `template-including-parent:: false` and the child `\t- Notes for <% current page %>`, and today's journal has no file
- **WHEN** a client runs `lsg.recentJournals`
- **THEN** today's journal has `template` with `name` `Daily` and `text` `- Notes for [[<today's title>]]`, and no file is written

#### Scenario: Today's journal file is empty

- **GIVEN** the setting names `Daily` and today's journal file holds only a newline
- **WHEN** a client runs `lsg.recentJournals`
- **THEN** today's journal has `template` with `name` `Daily`

#### Scenario: A journal with text, or a past journal

- **GIVEN** the setting names `Daily`, today's journal holds `- Met Ana`, and yesterday's journal has no file and a link names it
- **WHEN** a client runs `lsg.recentJournals`
- **THEN** both journals have `template` `null`

#### Scenario: No template set

- **GIVEN** `logseq/config.edn` sets no `:default-templates`
- **WHEN** a client runs `lsg.recentJournals` and today's journal has no file
- **THEN** today's journal has `template` `null`
