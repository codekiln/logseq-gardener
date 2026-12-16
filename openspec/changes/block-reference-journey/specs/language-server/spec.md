## ADDED Requirements

### Requirement: Match typed words without punctuation in block completion

After `((`, the server SHALL split the typed text into words of letters, digits and combining marks, leaving out punctuation, and SHALL offer each block whose text holds every one of those words, as Logseq's `((` menu does.

#### Scenario: Words written as links

- **WHEN** a block reads `[[apt]], [[pacman]], [[snap]]` and a client asks for completion after `((apt, pacman, snap,`
- **THEN** the answer offers that block

### Requirement: Run the block reference journey

`mise run lsp:journeys <garden>` SHALL also sample up to `--per-kind` blocks with an id that the garden references and that no other block writes, and up to `--per-kind` blocks of the latest journals without an id, each with at least three words of plain text. For each block it SHALL, in today's journal, type `- See ((` and the block's first three words, then one more word at a time, until completion lists the block among its first ten items; check that accepting the item writes `((id))`, with the block's own id when it has one; for a block without an id, run the item's command and check that the block's file holds the new id under the block; and check that hover on the reference shows the block's text and that go to definition opens the block's file at the block. Finding the block after its first three words SHALL be reported, not checked.

#### Scenario: A block without an id

- **WHEN** the journey samples a journal block without an id and accepts its completion item
- **THEN** the item's `lsg.writeBlockId` command writes `id::` and the new id under the block, and hover and go to definition then find the block
