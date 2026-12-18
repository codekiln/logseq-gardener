## Why

The block reference journey reported that the `((` menu never shows the block `Widen Grid [CTRL][2] [CMD][2]` in the encode garden (#1185). The journey builds what a person types by deleting brackets, so it typed `Widen Grid CTRL2 CMD2`, which nobody would type. Logseq 0.10.15's own `((` menu shows nothing for `Widen Grid CTRL2` either, and shows the block for `Widen Grid CTRL` and `Widen Grid CTRL 2`.

## What Changes

- The words the replay and the journeys type for a block split where one bracketed group meets the next, so `[CTRL][2]` becomes `CTRL 2`.
- The journey's hover check reads the hover text the same way.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: the block journey types bracket-joined words as separate words.

## Impact

`scripts/lsp/replay.py` and `tests/journeys/reference_a_block.lua`. The server is unchanged.
