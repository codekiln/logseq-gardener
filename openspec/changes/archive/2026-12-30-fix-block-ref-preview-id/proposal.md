## Why

In LazyVim, a `((` menu could leave `((id))` in a page with an id that no block holds: a broken block reference that nothing reports at the time. blink.cmp, LazyVim's completion menu, writes the selected item's text into the line as a preview while a person presses `<C-n>`. For a block with no id, that text held the new id the server had made for it. When the menu closed before the person accepted an item, the line kept the preview, and no block held the id. [Issue #1277 · A (( menu in LazyVim can leave ((id)) with an id no block holds after `<C-n>` presses](https://github.com/codekiln/logseq-gardener/issues/1277) reports it.

Logseq 0.10.15 writes a block's `id::` only when a person chooses the block (`block-on-chosen-handler` in `src/main/frontend/handler/editor.cljs`), so the reference and its id appear together.

## What Changes

- A `((` completion item for a block with no id leaves the typed text as it is with its own edit. Its `lsg.writeBlockId` command writes the reference in place of the typed text and the block's `id::` line together, when the person accepts the item.
- The command writes neither when the typed text or the block has changed.
- The Neovim plugin moves the cursor after the written reference, so the person can go on typing.
- `mise run nvim:lazyvim-check` fails when a `<C-n>` press or leaving the menu puts a reference to an id no block holds in the line, and when the cursor isn't after an accepted reference.
- A block that already has an id keeps today's item: its own edit writes `((id))`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a new block id and its reference are written by the item's command on accept, in every file, in place of the item's own edit and `additionalTextEdits`; the Neovim and journey checks follow.
- `neovim-plugin`: the LazyVim check fails on a reference to an id no block holds after `<C-n>` presses, and checks the cursor after an accept.

## Impact

- `crates/logseq-gardener-lsp/src/features/completion.rs` and `commands.rs`: the item and the `lsg.writeBlockId` command.
- `lua/lsg/server.lua` and `lua/lsg/completion.lua`: a `workspace/applyEdit` handler that places the cursor.
- `tests/lsp_block_ids.rs`, `tests/nvim/block_completion.lua`, `.mise/tasks/lsp/nvim-check` and `tests/journeys/reference_a_block.lua`.
- An editor that ignores a completion item's command no longer gets a reference to a block with no id. Every editor `lsg` supports runs the command.
