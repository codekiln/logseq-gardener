## Why

In Logseq, `/Number children` numbers each block one level under the block that holds the command, by toggling `logseq.order-list-type:: number` on each child. A list of steps under a heading block is the common case. `lsg lsp` completes `/Number list` for one block since [PR #936 — complete Logseq's /Number list command](https://github.com/codekiln/logseq-gardener/pull/936), so a person who wants a numbered list of steps in Neovim chooses that command once per step. [Issue #946 — Complete Logseq's /Number children command in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/946) scopes this change.

## What Changes

- `textDocument/completion` after a `/` also offers `Number children`, after `Number list`, in Logseq's order, on a block that has child blocks.
- A chosen command removes the typed `/…`. When no child has the value `number`, each child gets the property as `Number list` writes it. When any child has the value `number`, each child that has the property loses its line.
- A completion candidate from the SDK carries a list of edits to the block or to its children, and the server sends them all as `additionalTextEdits`.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention the command.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: completion of `/Number children`.

## Impact

- `crates/logseq-gardener-sdk/src/index/slash_commands.rs`: the new command and the edits it plans.
- `crates/logseq-gardener-sdk/src/index/completion.rs`: `Candidate::block_edit` becomes `Candidate::block_edits`.
- `crates/logseq-gardener-lsp/src/features/completion.rs`: one text edit per block edit.
- No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`commands-map` in Logseq 0.10.15's `commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L254-L259)
- [`:editor/toggle-children-number-list` in Logseq 0.10.15's `events.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/events.cljs#L966-L968)
- [`toggle-blocks-as-own-order-list!` in Logseq 0.10.15's `editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L96-L104)
