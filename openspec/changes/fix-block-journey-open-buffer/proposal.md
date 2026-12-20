## Why

A person who types `((` and the first words of a block in LazyVim expects the block in the menu. `mise run lsp:journeys` reported that a long block of today's journal never appeared, but the server offered it each time. The journey looked only for an item that writes the block's id with the `lsg.writeBlockId` command. For a block in the file being typed into, the server writes the id with `additionalTextEdits` instead, as [language-server spec: Write a new block id from completion](https://github.com/codekiln/logseq-gardener/blob/main/openspec/specs/language-server/spec.md#L570) requires. This change adds the first check that types into blink.cmp's own menu, so a report like this one can now be tested against what a person sees.

## What Changes

- The block reference journey recognises, accepts and verifies a block of the journal it types into, as well as a block of another file.
- The journey cuts hover text at a character, not a byte, so its result file stays valid UTF-8.
- `mise run nvim:lazyvim-check` also types `((` and a block's words into LazyVim's blink.cmp menu, picks the block, checks the reference and the block's id, then follows the reference with `gd` and returns with `<C-o>`.
- A server test types a long block, with the opening words of other blocks, in its own journal and on another page.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: the block reference journey covers a block of the journal being typed into.
- `neovim-plugin`: the LazyVim check covers block references through blink.cmp's menu.

## Impact

`tests/journeys/reference_a_block.lua`, a new `tests/nvim/block_completion.lua`, `.mise/tasks/nvim/lazyvim-check`, `tests/lsp_completion.rs`, and the docs journal. No product code changes.
