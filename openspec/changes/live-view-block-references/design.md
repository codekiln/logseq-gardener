**Decision:** `/_lsg/live/complete` answers after `((` with the language server's block items, each with the block's whole text as `documentation`. An item for a block without an `id::` also carries `write`: the block's file, where its bullet starts in that file's text, its first line and the new id. The browser writes `((uuid))` into the editor and keeps each chosen `write`. When the person leaves the block, the browser sends the kept writes with the block's text to `/_lsg/live/edit`. `lsg lsp` keeps only the writes whose `((id))` the saved text still holds. A write on the page being edited goes into the same buffer edit as the block's text; a write on another page goes through the id-only path of `lsg.writeBlockId`, as Neovim's completion writes it.

## Context

`lsg lsp` already completes block references in Neovim. `completions_for` finds matching blocks, leaves out the block under the cursor and its parents, as Logseq's `get-matched-blocks` does, and gives a block with no id a new id and a `BlockIdWrite`. The LSP item for such a block leaves the typed text alone and carries the command `lsg.writeBlockId`, which writes the `id::` line and the reference once the item is accepted.

The live view's block editor ([`live-view-completion`](../archive/2026-12-31-live-view-completion/design.md)) sends the editor's text and caret to `/_lsg/live/complete`, which runs the same completion over the page text with the editor's text in place of the block. It answers only for links, tags and properties. The editor keeps its text until the person leaves the block; `/_lsg/live/edit` then sends one edit to the Neovim buffer that made the page version the editor opened at, and refuses an edit for an older version as `stale`.

Logseq 0.10.15 starts the block search on `((` ([`commands.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L657-L658)), shows each matching block whole in the menu ([`block-search-auto-complete`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/editor.cljs#L178-L225)), and on a choice writes the reference and gives the block an `id::` when it has none (`block-on-chosen-handler` in [`handler/editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs)).

## Goals / Non-Goals

**Goals:**

- The browser offers the same blocks in the same order as Neovim at the same place.
- A chosen block without an id gains one in its file, so the reference resolves in Logseq, in the published site and in `lsg lsp`.
- Reuse #2239's menu and request; add no second menu.

**Non-Goals:**

- Block embeds (`{{embed ((`). They complete in Neovim through the same context, so they work here too, but this change doesn't test them separately.
- Writing the `id::` before the person leaves the block. See the decision below.

## Decisions

### The `id::` goes with the block's save, not at the choice

Logseq writes the `id::` when the block is chosen. The browser can't do that without breaking its own save: when the chosen block is on the page being edited, writing its `id::` changes the buffer, so the editor's version becomes old and its save is refused as `stale`. Sending the write with the save puts both in one buffer edit. For a block on another page, the write goes out right after the block's edit, so both reach Neovim together.

Alternative considered: write the `id::` at the choice, then have the server answer with the new version and the editor's new line. Rejected: the editor would have to change the version and line it names while open, and every sibling feature that reads them (Up and Down, `/` commands, undo) would have to follow.

A write whose `((id))` the saved text no longer holds is dropped, so a reference the person chose and then deleted leaves no `id::` behind. Logseq leaves that `id::` in place; dropping it keeps the page cleaner and changes nothing the person sees.

### Same-page writes go into the buffer text before the block's edit

`lsg lsp` checks each same-page write with `id_line_edit` against the buffer text of the version the editor opened at, inserts the `id::` lines, and moves the block's line down by the lines inserted above it. It then plans the block's edit on that text as it does today. `blocks::change` turns the old and new text into one edit, so Neovim gets one change and one undo step, and the confirmation that settles the edit reads the result as before.

The block offsets come from the index, which holds the buffer's text, not the editor's unsaved text, so they already count in the text the save starts from. The block being written and its parents are left out of the items, so a write never touches the block's own lines.

### Other pages use `lsg.writeBlockId`'s id-only path

`commands.rs` exposes the part of `write_block_id` that writes only the `id::` line: it reads the open buffer or the indexed file, checks the first line, and sends the edit with the buffer's version when it is open. The live view calls it in the session behind the page, as Neovim's accepted item does: it writes to the open buffer when Neovim has the file, and otherwise to the file.

### The browser carries the write

The item's `write` goes to the browser and comes back with the save, so `lsg lsp` keeps no state between the two requests. `lsg lsp` trusts it no more than a completion command's argument: the request needs the view's token, `id_line_edit` refuses a block whose first line changed or that already has an id, and a path outside the index and the open buffers is refused. What a request can newly do is add an `id::` line to a block on any page of the garden, not only the page in view, as Neovim's completion already can.

### A block chosen twice keeps one id

Each completion request gives a block without an id a new id, so choosing the same block twice would make two. The browser gives the second choice the id of the first, and `lsg lsp` keeps the first write for each block. A same-page write that `id_line_edit` refuses leaves the block's edit alone and shows a warning in Neovim, as an other-page refusal does.

### The documentation panel

Each block item carries `documentation`, the block's whole text as the LSP item's documentation holds it. The menu shows the selected item's documentation in a panel beside the menu, as blink.cmp does, and hides it for items without one. The menu asks after a change when the line before the caret holds `((`, as well as `[[`, `#` and `::`.

### Logseq parity rule

Block references make no page, so the page cases of [`.claude/rules/logseq-parity.md`](../../../.claude/rules/logseq-parity.md) don't apply.

## Risks / Trade-offs

- [The person picks a block, then the page changes in Neovim before they leave the block.] → The save is refused as `stale`, as any save is, and no `id::` is written, so no id is left without its reference.
- [Another page's `id::` edit lands but the block's edit is refused by Neovim.] → The other page gains an `id::` nothing references yet, which Logseq also leaves when a reference is deleted. It does no harm.
- [The edited block grew past the next block in the index, so the "block under the cursor" check names the wrong block.] → The live view maps the caret to the start of the block's own lines in the buffer text for that check, so the block and its parents stay out.

## Migration Plan

No migration.
