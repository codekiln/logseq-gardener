## Context

`GardenIndex::block_candidates` walks the garden's block ids and reads each block's first line from the source. Every bullet's start offset is in the parse, through `outline::Outline`, but the index keeps no list of bullets.

These facts shape the design:

- The encode garden holds about 143,000 bullets. A block query runs on each keystroke after `((`, so it cannot parse or normalize every page per request.
- Logseq writes a new property at the end of the property lines after a block's first line, or after the first line when there are none (`insert-property` in `src/main/frontend/util/property.cljs`). Its ids come from `new-block-id`, a datascript `squuid`: the first 32 bits are the Unix time in seconds.
- LSP `additionalTextEdits` apply only to the document being completed. An edit to another file needs a command that the server answers with `workspace/applyEdit`. Neovim's built-in completion and `blink.cmp` both run an item's `command` after inserting it.

## Goals / Non-Goals

**Goals:**

- Reference any block from `((`, as Logseq allows.
- Write the id line where Logseq writes it, so a page edited in both stays the same.
- Keep `((` completion within the epic's 100 ms target on the encode garden.

**Non-Goals:**

- A code action that copies a block reference from the cursor's block. The epic lists it under "Code actions".

## Decisions

### The index keeps each bullet's start and lower-case first line

`IndexedDocument` gains `bullets: Vec<(usize, String)>`, built when a document is read from the outline's bullet offsets, with the first line normalized as `search::normalize` does. A block query then checks `contains` on short strings, and the only allocation per match is the candidate. Bullets whose block already writes an id are skipped, because the block id path offers them.

### Blocks without an id need three typed characters

At one or two characters, nearly every bullet matches and the 100-item list says nothing useful. Blocks with an id stay available from the first character, as now.

### A candidate carries its own id and edit

`Candidate` gains `write_id: Option<BlockIdWrite>`, holding the path, the block's offset, its first line as written, the new id, and the insertion offset and text. The server turns it into `additionalTextEdits` or a command. Making an id per candidate is cheap, and an unused id costs nothing.

### The command checks the block again

Between the menu and the command, the person or another program may edit the file. The server passes the current text, the open buffer's or the file's, to `index::id_line_edit`, which checks the bullet, its first line and the absence of an id before it returns the edit. A changed block gives a refusal that the server shows.

### The block being typed is left out

The text typed after `((` is part of the current block's first line, so that block always matches. Logseq leaves the current block out of its block search, and `GardenIndex::completions_in` takes the document's path and leaves out the bullet that holds the cursor.

### Ids from the clock and a random hasher

The first eight hex digits are the Unix seconds. The rest come from `std::collections::hash_map::RandomState`, hashed with a counter, and set the UUID version 4 and variant bits, as `squuid` keeps them. This avoids a new dependency.

## Risks / Trade-offs

- [A client that ignores `command`] → The reference is inserted with an id no block writes yet, and the diagnostic for a broken block reference marks it.
- [A larger index] → About 10 MB for the encode garden's bullets.

## Resolved Questions

### 1 - Where does Logseq write a new id?

At the end of the property lines after the block's first line, or after the first line when there are none. `insert-property` in Logseq's `src/main/frontend/util/property.cljs` does this for file graphs.

A block whose text opens with something other than a paragraph or heading has no title line: `block-with-title?` in `src/main/frontend/format/mldoc.cljs` is true only for `Paragraph`, `Heading`, `Raw_Html` and `Hiccup`. For such a block `insert-property` puts the new property before every line of the block. `id_line_edit` does the same when the first line starts with a code fence, `>`, `|` or `#+`, which keeps the id out of a code block.

## Open Questions

None.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
