## Why

In Logseq, the "Toggle TODO" shortcut `mod+enter` moves the block under the cursor to its next task state. In Neovim the person retypes `TODO`, `DOING` or `DONE` by hand, and codekiln's encode garden holds more than 1,000 blocks that start with one of those words. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #739 — Move a block to its next task state in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/739) scopes this change.

## What Changes

- `lsg lsp` gains the command `lsg.cycleTask`. For the block at a position it sends one edit that writes the next task marker of Logseq's cycle: no marker, `TODO`, `DOING`, `DONE`, or `LATER`, `NOW`, `DONE`.
- The index reads `:preferred-workflow` and `:feature/enable-timetracking?` from `logseq/config.edn`.
- In a garden that tracks time, the command changes nothing for the steps where Logseq writes a `CLOCK:` line, and says why.
- The docs page `lsg/How To/Edit a Garden in Neovim` gives a `:LsgTask` command for Neovim, and `mise run lsp:nvim-check` runs it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the index plans the edit that moves a block to its next task state.
- `language-server`: the server runs `lsg.cycleTask`.

## Impact

- `crates/logseq-gardener-sdk/src/index/task_markers.rs` is new, and `garden_settings.rs` reads two more keys.
- `features/commands.rs` in `crates/logseq-gardener-lsp` runs the command and shares the `workspace/applyEdit` request with `lsg.blockReference`.
- `tests/lsp_task_markers.rs` is new, and `mise run lsp:nvim-check` gains a case.
- No new dependencies.
- codekiln's Neovim needs the `:LsgTask` command and a key in `logseq-gardener.lua` once mise installs the release.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
