## Why

In Logseq, a person who is writing a block presses `Mod+Enter` (Command on macOS, Control elsewhere) to make it a task, or to move the task to its next state, without leaving the block ([Issue #2268](https://github.com/codekiln/logseq-gardener/issues/2268), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). The live view's block editor does nothing on that key, so a Logseq user who writes a task list in the browser has to type each marker by hand or go back to Neovim. `lsg lsp` already plans the next marker for Neovim as `lsg.cycleTask`, so the browser needs one more action on the edit request it already sends for Enter and Tab.

## What Changes

- In the live view's block editor, `Mod+Enter` sends the editor's text with a new `cycle` action. `lsg lsp` writes the text and the block's next task marker into the Neovim buffer as one edit, so one undo step, planned as `lsg.cycleTask` plans it: no marker, then `LATER`, `NOW`, `DONE` and back to none, or `TODO`, `DOING`, `DONE` in a garden that sets `:preferred-workflow :todo`, with the `CLOCK:` line while the garden tracks time.
- A block with no text that `lsg.cycleTask` marks, such as an empty block or one that opens a code fence, gets the garden's first marker at its start, as Logseq's editor writes it.
- The editor opens again on the block, with the caret moved by the change in the marker's length, as Logseq moves it.
- The How To for the live view, the task-cycling row of the Logseq-Desktop-in-Neovim audit and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement cycles a task's marker from the block editor with `Mod+Enter`.

## Impact

- `crates/logseq-gardener-sdk/src/index/task_markers.rs`: a planner that reads the text it is given, not the index's copy of the page.
- `crates/logseq-gardener-lsp/src/features/live/`: the `cycle` action in `http.rs` and `mod.rs`, and the key in `live.js`.
- Tests in `tests/lsp_live_view.rs`, the SDK's unit tests and a browser check, `mise run live:cycle-browser-test`, run in CI.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Tasks page of the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
