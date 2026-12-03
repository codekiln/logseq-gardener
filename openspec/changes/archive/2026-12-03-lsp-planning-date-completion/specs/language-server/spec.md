## MODIFIED Requirements

### Requirement: Advertise completion

The `initialize` response SHALL advertise a completion provider with the trigger characters `[`, `#`, `(`, `:`, `/` and `<`.

#### Scenario: Read the capabilities

- **WHEN** a client reads the `initialize` response
- **THEN** `completionProvider.triggerCharacters` is `[`, `#`, `(`, `:`, `/` and `<`

## ADDED Requirements

### Requirement: Answer completion of a planning date

For `textDocument/completion` in a planning date context, the server SHALL answer with the index's planning date candidates by the local date of the computer it runs on. Each item SHALL carry the date and weekday as its `label`, the kind `Event`, the `detail` `today`, `tomorrow` or `yesterday` for that day, the candidate's filter text as `filterText`, and a `textEdit` that replaces the context's range with the candidate's inserted text. `isIncomplete` SHALL be true.

#### Scenario: The days from today

- **WHEN** a buffer holds `- TODO Sow the beans` and `  SCHEDULED: <` with the cursor at its end, and the client asks for completion
- **THEN** the answer holds 14 items of the kind `Event`, the first marked `today` and the second `tomorrow`, and each inserts its date and `>`

#### Scenario: A typed date and a paired `>`

- **WHEN** a buffer holds a line indented by a tab that reads `DEADLINE: <2026-12-25>` with the cursor before the `>` and the client applies the text edit of the item `2026-12-25 Fri`
- **THEN** the line reads `DEADLINE: <2026-12-25 Fri>` after its tab

#### Scenario: A time and a repeater stay

- **WHEN** a buffer holds `  SCHEDULED: <2026-12-24 Mon 10:00 .+1w>` with the cursor after `2026-12-24` and the client applies the text edit of the item `2026-12-24 Thu`
- **THEN** the line is `  SCHEDULED: <2026-12-24 Thu 10:00 .+1w>`
