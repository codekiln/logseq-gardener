## Why

The Journeys page listed referencing a block as the last untested journey (#1116), and the encode garden writes 540 block references. Its first run on the encode garden found that `((` completion left out `[[apt]], [[pacman]], [[snap]], [[Package/Repository]]` after `((apt, pacman, snap,`. Logseq's own `((` menu, read with a copy of the `parity:menu` driver, offers that block after both `apt, pacman, snap,` and `apt pacman snap`.

## What Changes

- `mise run lsp:journeys` runs a sixth journey, `tests/journeys/reference_a_block.lua`. It types `- See ((` and a block's first words until completion lists the block, accepts it, checks the `((id))` it writes and the `id::` the item's command writes for a block without one, then checks hover and go to definition.
- The journey samples blocks with an id that the garden references and blocks of the latest journals without an id.
- `((` completion matches the typed words without their punctuation, as Logseq's menu does.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: a block reference journey, and `((` completion that ignores punctuation in the typed words.

## Impact

`crates/logseq-gardener-sdk/src/index/completion.rs`, `scripts/lsp/journeys.py`, `tests/journeys/reference_a_block.lua`, and the Journeys reference page.
