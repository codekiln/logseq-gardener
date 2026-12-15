## ADDED Requirements

### Requirement: Run the task journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` texts of the tasks the garden's latest journals write, without their markers and leaving out texts with a slash, or one stand-in text when they write none. For each text it SHALL, in today's journal and with the Neovim guide's `:LsgTask` command, write the text and `/todo`, check that completion offers `TODO` and that applying it writes `TODO` at the start of the block, run `:LsgTask` and check for `DOING`, run it again and check for `DONE`, and run it on a block without a marker and check for the first marker of the garden's workflow: `TODO` when `logseq/config.edn` sets `:preferred-workflow :todo`, otherwise `LATER`. When the garden tracks time, the block SHALL hold an open clock line after `DOING` and a closed one after `DONE`; when it sets `:feature/enable-timetracking? false`, the block SHALL hold no clock line. The report SHALL name the workflow and whether the garden tracks time.

#### Scenario: The fixture garden
- **WHEN** a developer runs `mise run lsp:journeys tests/fixtures/lsp-garden --check`, whose journals write no task and which tracks time
- **THEN** the task journey uses the stand-in text, finds an open clock line after `DOING` and a closed one after `DONE`, every step passes, and the task exits 0

#### Scenario: A garden with the TODO workflow and no time tracking
- **WHEN** the garden sets `:preferred-workflow :todo` and `:feature/enable-timetracking? false`
- **THEN** the journey expects no clock line after `DOING` or `DONE`, and `TODO` on a block without a marker
