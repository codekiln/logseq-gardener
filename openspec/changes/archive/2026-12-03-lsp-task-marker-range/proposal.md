## Why

In Logseq, "Toggle TODO" on a selection of blocks moves each selected block to its own next task state. In Neovim, `lsg.cycleTask` takes one position, so marking five tasks takes five runs of `:LsgTask` on five lines. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #744 — Move every block of a selection to its next task state in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/744) scopes this change.

## What Changes

- The argument of `lsg.cycleTask` holds a `position`, as before, or a `range`. With a range, the server moves every block that has a line of its own in the range, each from its own marker, and sends the edits as one `workspace/applyEdit`.
- A block that a position is refused for stays as it is. The server says how many blocks it left because Logseq writes a `CLOCK:` line with their step.
- The `:LsgTask` command in `lsg/How To/Edit a Garden in Neovim` takes a line range, and the page gives a visual-mode key. `mise run lsp:nvim-check` runs the command on a range.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the index plans the next task states of the blocks of a range.
- `language-server`: `lsg.cycleTask` takes a range.

## Impact

- `crates/logseq-gardener-sdk/src/index/task_markers.rs` gains `GardenIndex::next_task_states` and `TaskSteps`, and `TaskRefusal` gains one reason.
- `features/commands.rs` in `crates/logseq-gardener-lsp` reads the range and sends several edits in one request.
- `tests/lsp_task_markers.rs` gains three tests, and `mise run lsp:nvim-check` gains a case.
- No new dependencies. A client that sends a `position` gets the answer it got before.
- codekiln's Neovim needs the `:LsgTask` command with a range and a visual-mode key in `logseq-gardener.lua` once mise installs the release.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
