## Context

blink.cmp's default in LazyVim, `selection.auto_insert`, applies the selected item's text edit to the line as a preview. When the preview moves the cursor past `))`, blink.cmp starts a new completion context and drops the preview's undo. The next request at that cursor finds no `((` being typed, so the menu closes and the preview stays in the line. For a block with no id, the preview held a new id that only the accept path would write under the block.

## Goals / Non-Goals

**Goals:**

- No preview, and no menu that closes early, leaves an id in the line that no block holds.
- Accepting an item still writes `((id))` and the block's `id::` line, as Logseq 0.10.15 does on choose.
- LazyVim's and blink.cmp's defaults stay as they are.

**Non-Goals:**

- Changing the item for a block that already has an id. Its preview writes an id a block holds.
- Changing blink.cmp's handling of previews.

## Decisions

### The item's own edit leaves the typed text; the command writes the reference

For a block with no id, the item's text edit covers the typed text up to the cursor and writes it back unchanged. The preview then changes nothing and keeps the cursor where it was, so blink.cmp keeps its context and the menu stays open. The item's `lsg.writeBlockId` command carries the referencing document, the offset after `((` and the typed text. It also carries the text after the cursor that completion replaces, such as the rest of the name and `))`, so a cursor inside the name leaves no text behind. On accept, the server checks that the document still holds `((` and that text there, and sends the id line and the reference in one workspace edit.

Alternatives considered:

- *A preview text with the block's words, such as `((Today the Neovim…))`.* A menu that closes early would leave that text, a broken reference of another kind.
- *Resolve the id in `completionItem/resolve`.* LSP lets a client resolve only the properties it lists, and blink.cmp applies the text edit it already has.

### The command writes nothing when either side has changed

If the block's first line or the typed text no longer matches, the server refuses, shows the reason and sends no edit. An editor that applies a workspace edit whole, as VS Code does, then writes both or neither. Neovim applies each document's edits on their own and skips a document whose buffer changed after the server read it, so a person who edits the block's buffer in that moment could get the reference without the id. The server doesn't wait for the editor's answer to the id line before it sends the reference: that would need a queue of pending edits like the live view's, for a gap a person can't type into.

### The Neovim plugin places the cursor

Neovim keeps the cursor's column through an edit that replaces the text around it, which can leave the cursor inside the new id. LSP gives a server no way to move the cursor with an edit, short of `window/showDocument`, which in Neovim also adds a jumplist and a tagstack entry. The plugin's `workspace/applyEdit` handler marks the start of a `Reference the block` edit in the current buffer when the cursor is on it, applies the edit with Neovim's handler, and moves the cursor after the reference.

## Risks / Trade-offs

- An editor that ignores an item's command writes no reference for a block with no id → every editor `lsg` supports runs commands, and Logseq's own order, the id on choose, needs the accept step.
- The command finds the typed text by offset → a person who edits the line between accept and the command gets a refusal message and the typed text, not a broken reference.
