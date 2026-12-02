## Why

In Logseq, "Copy block ref" on a block gives it an id and puts `((id))` in the clipboard. In Neovim the same step takes an `id::` line written by hand and the brackets typed around the id. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #691 — Copy a reference to the cursor's block from lsg lsp](https://github.com/codekiln/logseq-gardener/issues/691) scopes this step.

## What Changes

- Add an SDK query that gives the reference to the block that holds an offset of a document: the id the block writes, or a new id with the line that writes it.
- Add the command `lsg.blockReference` to `lsg lsp`. It answers with `((id))` and `{{embed ((id))}}` for the block at a position and sends `workspace/applyEdit` with the id line when the block has none.
- Show on the docs page `lsg/How To/Edit a Garden in Neovim` a `:LsgCopyBlockRef` command that copies the reference, and run it in `mise run lsp:nvim-check`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: gains the block reference query.
- `language-server`: gains the `lsg.blockReference` command.

## Impact

- `crates/logseq-gardener-sdk/src/index/new_ids.rs` gains `GardenIndex::block_reference_at`. `features/commands.rs` in `crates/logseq-gardener-lsp` gains the command and shares the id line edit with `lsg.writeBlockId`.
- `executeCommandProvider.commands` in the `initialize` response lists one more command.
- No new dependencies.
- New end-to-end test file `tests/lsp_block_reference.rs`.
- codekiln's Neovim needs the `:LsgCopyBlockRef` command in the dotfiles once a release ships this.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
