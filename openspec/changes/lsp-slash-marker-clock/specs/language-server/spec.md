## ADDED Requirements

### Requirement: A slash command that changes a task marker records the time

While the garden tracks time, a `/` task marker command SHALL also edit the block's `:LOGBOOK:` drawer with `additionalTextEdits` or with the item's own text, as Logseq 0.10.15 does when the block saves. `DOING` or `NOW` on a block without a marker, `DOING` on a `TODO` block and `NOW` on a `LATER` block SHALL write an open `CLOCK:` line, as `lsg.cycleTask` writes it. `DONE` on a `DOING` or `NOW` block, `TODO` on a `DOING` block and `LATER` on a `NOW` block SHALL close the logbook's open `CLOCK:` line. Other marker changes SHALL leave the logbook as it is.

#### Scenario: A task that starts

- **WHEN** a client applies the item `DOING` with its additional edits in `- buy pears /doing` followed by `- next`
- **THEN** the item's `detail` is `DOING`, and the buffer reads `- DOING buy pears `, `  :LOGBOOK:`, `  CLOCK: [<now>]`, `  :END:` and `- next`

#### Scenario: A task that ends

- **WHEN** a client applies the item `DONE` in `- DOING buy pears /done` whose logbook holds an open `CLOCK:` line
- **THEN** the first line reads `- DONE buy pears `, and the `CLOCK:` line gets `--[<now>] =>  ` and the time the task ran

#### Scenario: A marker change that Logseq does not time

- **WHEN** a client applies the item `DOING` in `- WAITING buy pears /doing`
- **THEN** the buffer reads `- DOING buy pears ` with no logbook

#### Scenario: A garden that tracks no time

- **WHEN** the garden's `logseq/config.edn` sets `:feature/enable-timetracking? false` and a client applies the item `DOING` in `- buy pears /doing`
- **THEN** the buffer reads `- DOING buy pears ` with no logbook

#### Scenario: The cursor stays on the first line

- **WHEN** a client that takes snippets applies the item `DOING` in `- buy pears /doing`
- **THEN** the cursor ends where the typed command was, before the logbook
