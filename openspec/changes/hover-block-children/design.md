## Context

`GardenIndex::block_summary` builds the hover for a block reference from the page's outline. It already shows the page, the parent blocks and up to five lines of the block. Logseq's preview renders `db/get-block-and-children` through `blocks-container`, which draws the whole subtree and keeps a collapsed block's children hidden.

## Goals / Non-Goals

**Goals:** show what the referenced block holds, in the order and nesting Logseq shows it, and keep the hover short enough to read in a floating window.

**Non-Goals:** rendering each child's later lines, its properties or its own references; the hover shows one line per child.

## Decisions

- **One line per child.** Each child shows its first line without its dash, indented two spaces for each level below the block. A floating window in Neovim has room for an outline's shape, not for each child's body. Showing whole children would push the reference count far down.
- **Stop after 10 blocks, then say how many more.** The page hover already stops its Hierarchy list after a fixed number of rows and says how many pages it left out; the block hover does the same with `SUMMARY_CHILD_ROWS` = 10 and "N more blocks". Ten rows fit in a floating window next to the five lines of the block itself. The count includes only the blocks Logseq would show, so it leaves out the children of collapsed blocks.
- **Honour `collapsed:: true`.** A collapsed block, the referenced block included, hides its children in Logseq's preview, so the hover hides them too.

## Risks / Trade-offs

- [A child whose first line is long makes a wide hover] → Neovim wraps the floating window; the line is left as written so links and tags keep their text.
- [A child whose first line opens a code fence would turn the rest of the hover into code] → the hover escapes that line's backticks or tildes, so the fence shows as written.
