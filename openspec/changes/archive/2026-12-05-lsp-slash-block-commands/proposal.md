## Why

In Logseq, `/TODO` makes the block a task, `/A` gives it priority A, and `/h2` makes it a heading, wherever the cursor is in the block. In Neovim, `lsg lsp` completes the `/` commands that write text, such as `/Today`, but offers nothing for these, so a task marker, a priority or a heading's `#` marks are typed by hand at the start of the line. `lsg.cycleTask` and `lsg.setPriority` change a marker or a priority from a key, but a person coming from Logseq types `/` first. [Issue #925 — Complete Logseq's / commands that change the block, such as /TODO, /A and /h2](https://github.com/codekiln/logseq-gardener/issues/925) scopes this change.

## What Changes

- `textDocument/completion` after a `/` also offers `h1` to `h6`, the task markers `LATER`, `NOW`, `TODO`, `DOING`, `DONE`, `WAITING` and `CANCELED`, and the priorities `A`, `B` and `C`, in Logseq's order, with the markers of the garden's `:preferred-workflow` first.
- A chosen command removes the typed `/…` and changes the block's first line with `additionalTextEdits`: the marker goes at the start of the block's text, the priority after the marker, and the heading's `#` marks before both.
- The `/` context accepts digits after the first letter, so `/h2` opens the menu.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention the new commands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion of `/` commands that change the block.

## Impact

- `crates/logseq-gardener-sdk/src/index/slash_commands.rs`: the new commands and the edits they plan.
- `crates/logseq-gardener-sdk/src/index/completion.rs`: `Candidate::block_edit`, the `/` context with digits, and `GardenIndex::completions_in`, which takes the buffer's text.
- `crates/logseq-gardener-sdk/src/index/task_markers.rs` and `priorities.rs`: the marker and priority edits, shared with `lsg.cycleTask` and `lsg.setPriority`.
- `crates/logseq-gardener-lsp/src/features/completion.rs`: answers a block edit as `additionalTextEdits`.
- No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`->marker`, `->priority`, `get-preferred-workflow` and `->heading` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L84-L140)
- [`commands-map` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L218-L310)
- [`set-marker`, `set-priority` and `set-markdown-heading` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L576-L650)
