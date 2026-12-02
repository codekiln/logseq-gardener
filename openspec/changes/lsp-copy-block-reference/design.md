## Context

`lsg lsp` already writes a new `id::` line when `((` completion picks a block without an id: `new_block_id` makes the id, `id_line_edit` places the line where Logseq's `insert-property` writes it, and the `lsg.writeBlockId` command sends the line to the editor with `workspace/applyEdit`. The index lists every bullet of a document by the start of its line and every block that writes a valid id.

These facts shape the design:

- Logseq's "Copy block ref" sets the block's id and then copies the reference: [`copy-block-ref!` in `editor.cljs`, Logseq 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L968-L973). "Copy block embed" calls the same function and copies `{{embed ((id))}}`.
- A language server has no access to the editor's registers or the system clipboard. The Language Server Protocol lets a command answer `workspace/executeCommand` with any value.
- Neovim holds a buffer's changes back for a moment before it sends them to a server. `Client:request` sends them first when it is given the buffer's number.

## Goals / Non-Goals

**Goals:**

- Copy a reference to the block under the cursor in one step in Neovim, and give the block an id when it has none.
- Write the id where Logseq writes it, with the code `lsg.writeBlockId` already uses.

**Non-Goals:**

- Offer the command as a code action. An editor discards what a code action's command answers, so the reference would reach nobody.
- Copy references to several selected blocks at once.

## Decisions

### The command answers with the text and the editor copies it

`lsg.blockReference` answers `workspace/executeCommand` with `id`, `reference`, `embed` and `wroteId`. The documented Neovim command puts `reference`, or `embed` with `!`, in the unnamed register and the system clipboard.

### The argument is a text document position

The one argument holds `textDocument` and `position`, the shape `vim.lsp.util.make_position_params()` builds and other editors build for hover and definition.

### The block is the last bullet that starts at or before the position

The cursor may be on the block's first line, on a later line of its text or on one of its property lines. A position in the page properties above the first bullet is in no block, and the command answers with an error and a `window/showMessage` warning.

### The id line reaches the editor as a workspace edit

The server sends `workspace/applyEdit` with the id line before it answers, carrying the buffer's version when the document is open, as `lsg.writeBlockId` does. Both commands build the edit with one function. The server itself writes no file.

### A duplicated id that Logseq gives to another block is refused

When several blocks write one id, Logseq keeps it on the block it reads first. A reference copied from one of the other blocks would lead to that first block, so the command answers with an error that names the id. The duplicate id diagnostic already marks the line.

## Risks / Trade-offs

- [The editor refuses the edit, and the copied reference names an id no block writes] → The diagnostic for a block reference whose id no block writes marks the pasted reference. The documented Neovim command passes the buffer's number, so Neovim sends unsent changes before the request and the edit matches the buffer's version.
- [Running the command twice on one block before the editor reports the first edit gives two ids] → The same buffer number makes Neovim send the first edit's change before the second request. `mise run lsp:nvim-check` runs the command twice in a row and expects one id.

## Resolved Questions

### 1 - Should the answer hold the embed too?

Yes. Logseq offers "Copy block embed" beside "Copy block ref", and the embed costs one more string in the answer.

### 2 - How long does the command take on the encode garden?

With a release build on the encode garden's 10,720 pages and journals, 300 requests at random lines took 0.08 ms at the 95th percentile.

## Open Questions

None.
