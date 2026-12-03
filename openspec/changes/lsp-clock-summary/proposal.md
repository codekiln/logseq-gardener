## Why

Logseq shows how long a task ran: beside a `TODO`, `LATER` or `DONE` block whose logbook holds finished `CLOCK:` lines, it prints the total, such as `1h20m`, and a tooltip lists the lines. `lsg.cycleTask` writes those lines since [PR #769 — write CLOCK lines when a task starts or ends](https://github.com/codekiln/logseq-gardener/pull/769), but Neovim shows them only as raw lines inside the block, and the person adds the durations in their head. An inlay hint, the text an editor draws beside a line without changing the file, already shows a referenced block's text in Neovim, so the total fits there with no change to the editor's configuration. The design's Context gives Logseq's code for the summary. [Issue #773 — Show how long a task ran as an inlay hint in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/773) scopes this change.

## What Changes

- The index adds up the finished `CLOCK:` lines of each `TODO`, `LATER` or `DONE` block's `:LOGBOOK:` drawer, while the garden tracks time.
- `textDocument/inlayHint` answers a hint with that total at the end of the block's first line, after any block reference hints on that line. Its tooltip lists the latest finished lines, newest first.
- A block whose lines add up to no time, a running task, and a garden that sets `:feature/enable-timetracking? false` get no hint.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the index gives the clock summary of each task block in a range.
- `language-server`: the inlay hints of a document include the clock summaries.

## Impact

- `crates/logseq-gardener-sdk/src/index/logbook.rs` reads the durations of a block's logbook.
- `crates/logseq-gardener-lsp/src/features/inlay_hints.rs` adds the summaries to the answer.
- `tests/lsp_inlay_hints.rs` checks the hint, its tooltip, an unsaved edit and a garden that tracks no time.
- No new dependencies. codekiln's Neovim needs no change: it already shows the server's inlay hints in a garden.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
