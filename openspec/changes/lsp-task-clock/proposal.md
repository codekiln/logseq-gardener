## Why

Logseq records how long a task ran. While a garden tracks time, which is Logseq's default, moving a task to `DOING` or `NOW` writes a `CLOCK:` line into the block's logbook, and moving it to `DONE` writes the end time and the duration on that line. `lsg.cycleTask` writes no clock lines, so in such a garden it refuses those steps, and `:LsgTask` in Neovim stops after the first marker. The person then edits the marker and the logbook by hand, or opens Logseq. Writing the lines Logseq writes lets the command work in every garden. The design's Context gives Logseq's code for each line. [Issue #768 — Write CLOCK lines when lsg.cycleTask starts or ends a task](https://github.com/codekiln/logseq-gardener/issues/768) scopes this change.

## What Changes

- In a garden that tracks time, `lsg.cycleTask` writes `CLOCK: [<local time>]` into the block's `:LOGBOOK:` drawer when the block moves from `TODO` to `DOING` or from `LATER` to `NOW`, and creates the drawer after the block's properties when the block has none.
- When the block moves from `DOING` or `NOW` to `DONE`, the edit closes the drawer's open clock line with the end time and the duration.
- The times leave out the seconds when `:logbook/settings` sets `:with-second-support? false`.
- **BREAKING** for a client that reads the answer: the server no longer refuses those steps, and the answer for a range no longer holds `clocked`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the index reads `:with-second-support?`, and the plan of a task step holds the logbook edit while the garden tracks time.
- `language-server`: `lsg.cycleTask` sends the logbook edit with the marker edit, at the computer's local time, and stops refusing the steps that write a clock line.

## Impact

- `crates/logseq-gardener-sdk/src/index/logbook.rs` is new. `task_markers.rs` takes the time of the step and returns a list of edits for each block.
- `crates/logseq-gardener-lsp/src/clock.rs` reads the local time of day as well as the date.
- `tests/lsp_task_markers.rs` and `mise run lsp:nvim-check` check the clock lines.
- No new dependencies.
- codekiln's Neovim needs no change: `:LsgTask` applies whatever edit the server sends.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
