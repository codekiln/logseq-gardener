## Why

The Journeys page lists tagging a block as the last untested journey but one (#1108). Writing it showed that the journeys share one copy of the garden, so the rename journey renames pages that a later journey looks for.

## What Changes

- `mise run lsp:journeys` runs a fifth journey, `tests/journeys/tag_a_block.lua`: it types `- Note #` and the start of a tag the garden writes, four characters at a time and never past a space, accepts the item, checks that it writes `#name` or `#[[name]]`, and goes to the tag's definition, which for a page without a file is the file Logseq would create.
- The journey samples names the whole garden writes after `#` or in a `tags::` value, since the latest journals write few tags.
- Each journey runs on a fresh copy of the garden.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: a tag journey, and a fresh garden copy for each journey.

## Impact

`scripts/lsp/journeys.py`, `tests/journeys/tag_a_block.lua`, and the Journeys reference page.
