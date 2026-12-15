## Why

After links, tasks are what the encode garden's latest journals write most: 22 `DONE` blocks in the last 30 journals. `lsg.cycleTask` and the `/todo` completion item are checked only on the fixture garden, which tracks time and uses the default workflow, and the Journeys page lists "Mark a block TODO, then DONE" as untested (#1099).

## What Changes

- `mise run lsp:journeys` runs a third journey, `tests/journeys/write_a_task.lua`: on a copy of the garden, with the Neovim guide's `:LsgTask` command, it types a task text and `/todo`, picks `TODO`, runs `:LsgTask` to `DOING` and `DONE`, and runs `:LsgTask` on a block without a marker.
- The journey samples task texts from the garden's latest journals and reads the garden's `:preferred-workflow` and `:feature/enable-timetracking?`, so it expects clock lines only where the garden tracks time and the workflow's own first marker.
- The Journeys reference page marks the journey as passing and describes its steps.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: a task journey.

## Impact

`scripts/lsp/journeys.py`, `tests/journeys/write_a_task.lua`, and the Journeys reference page.
