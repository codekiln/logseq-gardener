## Why

`((` completion in `lsg lsp` offers only blocks that already write `id::`. The encode garden holds about 143,000 bullets and 705 block ids, so the menu leaves out more than 99% of the blocks a person might reference. Logseq writes an `id::` on any block the moment someone copies a reference to it. [Issue #676 — Write a block id when lsg lsp completes a reference to a block without one](https://github.com/codekiln/logseq-gardener/issues/676) brings that behavior to the editor; [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) lists it as "Mint block ids".

## What Changes

- Offer blocks without an id after `((` once the typed text holds at least three characters, matched by their first line as blocks with an id are.
- A candidate for a block without an id carries a new id in Logseq's form and the edit that writes `id:: <id>` on the block where Logseq would write it: at the end of the property lines after the block's first line, or on the line after the first line.
- In `lsg lsp`, write that line with `additionalTextEdits` when the block is in the buffer being completed, and with a `lsg.writeBlockId` command answered through `workspace/applyEdit` when it is in another file.
- Refuse the command, with a message to the person, when the block's first line no longer matches.
- Advertise `lsg.writeBlockId` in `executeCommandProvider`.
- Check the cross-file case in `mise run lsp:nvim-check`, and document it on `lsg/How To/Edit a Garden in Neovim`, in `lsg lsp help` and in the command-line reference.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: block candidates include blocks without an id, and the index plans the edit that writes a new id.
- `language-server`: completion items write the id, the server runs `lsg.writeBlockId`, and the Neovim check covers it.

## Impact

- `crates/logseq-gardener-sdk/src/index/completion.rs` and a new `index/block_ids.rs`; `IndexedDocument` keeps each bullet's start and lower-case first line.
- `crates/logseq-gardener-lsp`: completion items, a new `features/commands.rs`, and `executeCommandProvider` in the capabilities.
- No new dependencies. The id comes from the system clock and the standard library's randomly seeded hasher.
- Memory: the index holds one short string per bullet, about 10 MB for the encode garden.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
