## Context

Logseq 0.10.15 draws the number of blocks that reference a block at the block's right, and a click lists them below the block ([`block-refs-count`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2378-L2393)). `lsg lsp` already shows the count in `K`'s hover on the block's `id::` value and lists the places with `gr` there. It already answers `textDocument/codeLens` for namespace pages, and the plugin turns code lenses on by default.

## Goals / Non-Goals

**Goals:**

- Show the count on every referenced block without moving the cursor.
- List the references from the count in one step.
- Keep the count right while other buffers change.

**Non-Goals:**

- Listing the referencing blocks inside the page under the block, as Logseq does. Neovim has no place to draw a list of blocks inside a buffer; the quickfix list is where LazyVim puts a list of places.
- A count on page references; Logseq draws none on a page's blocks.

## Decisions

**A code lens, not an inlay hint.** The count belongs to a whole block and runs an action when chosen, which is what a code lens is: the plugin turns code lenses on, and LazyVim runs one with `<leader>cc`. An inlay hint sits inside a line and runs nothing. This follows the "the right sidebar or a references panel" row of [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md), and reuses the `codelens` option and the `lsg_codelens` switch people already have.

**Count blocks, not places.** Logseq counts `:block/_refs`, the blocks that reference the block, so a block that writes `((id))` twice counts once. `K`'s count today counts places; it moves to blocks too, so the two numbers agree. The list still shows each place, as `gr` does.

**The command takes the id.** `lsg.blockReferences` takes the block's id and answers with locations, which works for any editor that runs the command on the server. The plugin registers a client handler that calls the server and fills the quickfix list, as `:Lsg unlinked` does.

**Refresh when another document changes the count.** Inlay hints already keep a copy of each open document's hints and send `workspace/inlayHint/refresh` when they change. The lenses do the same with `workspace/codeLens/refresh`, so a reference written in one buffer updates the count in another.

## Risks / Trade-offs

- [A large page with many referenced blocks] → The count reads only the documents that reference each id, through the index's map from block id to documents. It reads each referencing document's bullet starts once for all the ids of the page, and a lens request for an open page reuses the lenses the last refresh found.
- [Neovim 0.12 draws a lens on a line of its own above the block, so a page with many referenced blocks grows taller] → The block's own text does not move, and `lsg_codelens` or the `codelens` option turns the counts off.
