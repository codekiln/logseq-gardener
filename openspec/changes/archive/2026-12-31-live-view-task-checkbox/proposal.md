## Why

Ticking off a task is the click a person makes most in a Logseq journal, and the live view draws every checkbox disabled. `lsg lsp` already plans Logseq's checkbox click for `:Lsg done`, so the browser only needs to ask for it. [Issue #2186](https://github.com/codekiln/logseq-gardener/issues/2186) asks for this as part of [Issue #1306](https://github.com/codekiln/logseq-gardener/issues/1306), the live editor epic.

## What Changes

- In the live view, the checkbox of each task in the page's own outline can be clicked. A click on an open task makes it `DONE`, and a click on a `DONE` task opens it again, in the Neovim buffer, unsaved.
- `lsg lsp` plans the click with the same code as `:Lsg done` (`lsg.toggleTaskDone`), so Neovim and the browser write the same text, `CLOCK:` lines and repeating dates included.
- The click is confirmed as a text edit is: it lands when Neovim's next change holds the planned text, and the browser shows any other result beside the block.
- The published site keeps its checkboxes disabled.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `live-web-view`: adds a requirement for checking and unchecking a task from the browser.

## Impact

- `crates/logseq-gardener-lsp/src/features/live/`: a new `POST /_lsg/live/check` route, a new request to the main loop, and the browser script that enables the checkboxes and sends the click.
- `GardenIndex::toggle_task_done` in `logseq-gardener-sdk` is reused unchanged.
- The user guide page on the live view and the audit row for checking a task.
