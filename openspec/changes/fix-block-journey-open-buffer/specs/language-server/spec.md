## MODIFIED Requirements

### Requirement: Run the block reference journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` blocks with an id that the garden references and that no other block writes, and up to `--per-kind` blocks of the latest journals without an id, each with at least three words of plain text. For each block it SHALL, in today's journal, type `- See ((` and the block's first three words, then one more word at a time, until completion lists the block among its first ten items; check that accepting the item writes `((id))`, with the block's own id when it has one; for a block without an id, apply the item's `additionalTextEdits` when the block is in today's journal and run the item's command otherwise, and check that the block's file holds the new id under the block; and check that hover on the reference shows the block's text and that go to definition opens the block's file at the block. Finding the block after its first three words SHALL be reported, not checked. The journey SHALL write every step's detail as valid UTF-8.

#### Scenario: A block without an id in another file

- **WHEN** the journey samples a journal block without an id, in a file other than today's journal, and accepts its completion item
- **THEN** the item's `lsg.writeBlockId` command writes `id::` and the new id under the block, and hover and go to definition then find the block

#### Scenario: A block without an id in today's journal

- **WHEN** the journey samples a block without an id from the journal that is today's journal, and accepts its completion item
- **THEN** the item's `additionalTextEdits` write `id::` and the new id under the block in the buffer, the reference holds that id, and hover and go to definition then find the block
