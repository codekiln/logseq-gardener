## Why

The block reference journey failed on a block in the encode garden's `journals/2026_11_21.md` whose text holds two spaces in a row (#1164). The server collapses each run of spaces when it offers a block's first line, but the journey compared that line with the block's text as written, so it never found the item and reported a miss that a person would not see.

## What Changes

- The journey samples each block's text with each run of spaces collapsed to one, as the server offers it.
- The journey collapses spaces in the block's file line before it compares that line with the sample, when it looks for the `id::` line and when it checks go to definition.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: the block reference journey compares block text with runs of spaces collapsed.

## Impact

`scripts/lsp/journeys.py` and `tests/journeys/reference_a_block.lua`. The server is unchanged.
