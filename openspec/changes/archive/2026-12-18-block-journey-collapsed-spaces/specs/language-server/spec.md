## ADDED Requirements

### Requirement: Block journey compares text with runs of spaces collapsed

The block reference journey of `mise run lsp:journeys` SHALL compare a block's text with each run of spaces collapsed to one space, both in the completion item's first line and in the block's file line, because the server collapses spaces in the text it offers.

#### Scenario: A block with two spaces in a row

- **WHEN** the journey samples a block written as `ensure the [[Page]]  for [[Other]]`, with two spaces before `for`
- **THEN** it finds the block's completion item, finds the block's `id::` line in its file, and checks that go to definition opens the block
