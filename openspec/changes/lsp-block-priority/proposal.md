## Why

In Logseq, the slash commands `/A`, `/B` and `/C` set a block's priority: `[#A]`, `[#B]` or `[#C]` after the task marker, in place of the priority the block had. In Neovim the person types the priority by hand, finds the right place for it after the marker, and deletes the old one. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #749 — Set a block's priority from lsg lsp](https://github.com/codekiln/logseq-gardener/issues/749) scopes this change.

## What Changes

- `lsg lsp` gains the command `lsg.setPriority`. It takes a document, a position or a range, and the priority `A`, `B` or `C`, and sends one edit that writes the priority into the first line of each block, where Logseq writes it.
- A block that has another priority gets the new one in its place. A block that already has the priority asked for stays as it is.
- The docs page `lsg/How To/Edit a Garden in Neovim` gives a `:LsgPriority` command for Neovim, and `mise run lsp:nvim-check` runs it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the index plans the edit that sets the priority of a block, or of every block of a range.
- `language-server`: the server runs `lsg.setPriority`.

## Impact

- `crates/logseq-gardener-sdk/src/index/priorities.rs` is new, and shares how it finds a block's first line of text with `task_markers.rs`.
- `features/commands.rs` in `crates/logseq-gardener-lsp` runs the command with the `workspace/applyEdit` request that `lsg.cycleTask` sends.
- `tests/lsp_priorities.rs` is new, and `mise run lsp:nvim-check` gains a case.
- No new dependencies.
- codekiln's Neovim needs the `:LsgPriority` command in `logseq-gardener.lua` once mise installs the release.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
