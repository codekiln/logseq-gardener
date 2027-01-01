## Why

In Logseq, a person who has selected blocks presses `Mod+Enter` (Command on macOS, Control elsewhere) to move each of them to its next task state at once, such as turning a list of notes into `LATER` tasks ([Issue #2292](https://github.com/codekiln/logseq-gardener/issues/2292), part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306)). The live view already cycles the one block its editor holds, and it already selects blocks, but the selection ignores keys with Control or Command, so the person has to open each block in turn. `lsg lsp` already plans the next marker of a block from the text it is given, so the browser needs only to name the selected blocks on the edit request it already sends.

## What Changes

- With blocks selected in the live view, `Mod+Enter` sends one `cycle` edit that names every selected block's line. `lsg lsp` moves each block to its next task state from the marker it has, as the block editor's `Mod+Enter` plans it, and sends the result to Neovim as one edit, so one undo step.
- A selected block whose lines are all blank stays as it is, as Logseq skips a block with empty content.
- The same blocks stay selected after the change.
- The How To for the live view, the task-cycling row of the Logseq-Desktop-in-Neovim audit and the Changelog say so.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-web-view`: a new requirement cycles the task markers of the selected blocks with `Mod+Enter`.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: the `cycle` action with `lines` in `http.rs` and `mod.rs`, and the key in `live.js`.
- Tests in `tests/lsp_live_view.rs` and the browser check `mise run live:cycle-browser-test`, which CI already runs.
- Docs: `lsg/How-To/See-a-Page-Live-in-a-Browser` and the Tasks page of the Logseq-Desktop-in-Neovim audit.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify.md)
