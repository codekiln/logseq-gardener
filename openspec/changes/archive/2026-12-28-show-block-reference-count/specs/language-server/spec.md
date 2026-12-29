## ADDED Requirements

### Requirement: Count the references to a block in a code lens

Logseq 0.10.15 shows, at the right of each block that other blocks reference, the number of blocks that reference it, `(count (:block/_refs block))`, and shows nothing when the number is zero ([`block-refs-count` in block.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2378-L2393)). A block's references are the blocks that write `((uuid))` or `{{embed ((uuid))}}` with its id, so a block that writes the reference twice counts once.

For each block of a document that gives a block its id, as `GardenIndex::block` reads the id, `textDocument/codeLens` SHALL answer with a lens on the block's first line when at least one block references the id. The lens SHALL be titled `1 reference` or `N references`, where N is the number of distinct blocks that hold a block reference or block embed of the id, the page properties before a page's first bullet counting as one block. Its command SHALL be `lsg.blockReferences` with the block's id as its argument. A block whose id no block references, and a block whose id an earlier block already gives, SHALL get no lens. The lens on a namespace page's first line SHALL stay as it is.

The lens counts references to blocks and decides no page that `lsg` knows, offers, shows or publishes, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A block that two blocks reference

- **WHEN** a client asks for the code lenses of a page whose block has `id:: 66f1a2b0-0000-4000-8000-0000000000aa`, and one block of another page writes `((66f1a2b0-0000-4000-8000-0000000000aa))` twice while a third block embeds it
- **THEN** the answer holds a lens on that block's bullet line titled `2 references` whose command is `lsg.blockReferences` with the argument `66f1a2b0-0000-4000-8000-0000000000aa`

#### Scenario: A block no one references

- **WHEN** a client asks for the code lenses of a page whose only block has an `id::` that no block references
- **THEN** the answer is empty

#### Scenario: An unsaved reference

- **WHEN** an open buffer gains a block that writes a reference to a block of another open page
- **THEN** the lens of the referenced block counts one more block, and the server sends `workspace/codeLens/refresh` when the client supports it

### Requirement: List the references to a block with a command

`lsg lsp` SHALL list `lsg.blockReferences` in `executeCommandProvider`. Given a block id, the command SHALL answer with the location of every block reference and block embed of the id, in path and then source order, the same locations `textDocument/references` gives on the block's `id::` value without its declaration. An id that no block references SHALL get an empty list.

#### Scenario: Run the lens command

- **WHEN** a client runs `lsg.blockReferences` with the id of a block that one block references and another embeds
- **THEN** the answer holds two locations, the reference and the embed

### Requirement: Count the blocks that reference a block in its hover

The reference count of a block's hover SHALL count the blocks that reference it, as its code lens does, so a block that writes a reference twice counts once.

#### Scenario: A block that writes a reference twice

- **WHEN** a client hovers a reference to a block that only one block references, and that block writes the reference twice
- **THEN** the hover ends with `1 reference`
