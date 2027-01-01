## Decision

The browser decides where a drop lands, with Logseq 0.10.15's rule, and sends one `drop` edit request naming the dragged blocks by line, the target block by line and the place: `top`, `sibling` or `nested`. `lsg lsp` plans the move on the page text in a new `blocks::drop_blocks` and sends it to Neovim as one edit, as it sends the move keys. The browser knows the pointer and the server knows the text, so each side does the part it can see, as the zoomed Enter split already does.

## Context

Options for sending the drop, compared:

- **One `drop` request with the target and place (chosen).** One request, one `workspace/applyEdit`, one undo step. The server checks that the target is outside the moved blocks, so a stale or crafted request can't lose text.
- **A series of move-key requests.** The browser could repeat `move-up`, `indent` and so on until the blocks reach the target. Each step is its own undo step and its own round trip, and some places, such as a first child of a block far away, need a long, fragile sequence.
- **The browser writes the new text.** The browser doesn't hold the page's text, only the drawn HTML, so it can't.

Logseq 0.10.15 decides the place in `block-drag-over` ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2623-L2643)): `top` when the block is the first in its list and the pointer is within 16 pixels of the block's top; otherwise `nested` when the pointer is more than 50 pixels right of the block's left edge; otherwise `sibling`. `block-drop` moves the selected blocks when there is a selection, and the dragged block otherwise ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2659-L2671)). `dnd/move-blocks` then puts the blocks before the target for `top`, after the target and its children for `sibling`, and first among the target's children for `nested` ([`dnd.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/dnd.cljs#L11-L58)). `outliner-core/move-blocks` does nothing when the target is one of the blocks or inside one of them ([`core.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/outliner/core.cljs#L717-L758)), and moves only the top-level blocks of the selection, with their children.

The live view already moves blocks through `/_lsg/live/edit`: `Mod+Shift+Up` sends `move-up`, and the selection sends it with `last` ([PR #2293 · live-view-selection-edits](https://github.com/codekiln/logseq-gardener/pull/2293)). The bullet is an `<a class="bullet">`, which the browser already lets a person drag.

## Goals / Non-Goals

**Goals:**

- Drag one block, or the selection, to any shown place on the page, as in Logseq, in one undo step.
- Keep the change small and apart from the sibling live-view work in the same files.

**Non-Goals:**

- Dropping a block on another page, such as one open in the right sidebar; `lsg.moveBlocks` can follow in its own issue.
- Alt+drop, which in Logseq inserts a reference to the block instead of moving it.

## Decisions

- **The place names Logseq's words.** The request carries `to: "top" | "sibling" | "nested"`, the three values of Logseq's `*move-to`, so the code reads against Logseq's source.
- **The selection is dragged only when the dragged bullet belongs to it.** Logseq drags the selection whenever one exists. In the live view, pressing a bullet that isn't selected to drag it clears the selection, so dragging an unselected block moves only that block, which is what the person sees highlighted.
- **Moved lines take the target's indentation.** Each moved block loses its own leading whitespace and gains the target's, plus a tab for `nested` or the target's first child's indentation when the target has children, as `blocks::insert` indents a new child. Lines inside a moved block keep their indentation relative to the block.
- **A `nested` drop leaves `collapsed:: true` as it is.** Logseq's `insert-blocks` doesn't open the target; the moved blocks show once the person opens it.
- **Blank lines stay where they are.** A moved block takes its lines without the blank lines that end it, as `move_blocks` does, so the page's spacing doesn't travel with the block.
- **An open block editor saves first.** As the block menu does, the drop blurs the editor, waits for its save, and finds the blocks again by their paths, because the save can change line numbers.
- **The selection clears after the drop**, as Logseq's `block-drag-end` unhighlights the blocks.

## Risks / Trade-offs

- [The page changes between drag start and drop] → The browser remembers the page version shown when the drag starts and refuses a drop after Neovim changed the page, reported as `stale` beside the dragged block. The request also names the version, so the server refuses an edit of an older one, like any edit.
- [An embed or a query inside a block shows another page's blocks, which carry no line] → A drag over them shows no line and takes no drop, so the block that holds them doesn't take it as a child.
- [Logseq's pixel thresholds assume Logseq's layout] → The live view's outline uses Logseq's bullet and indent sizes, so 16 and 50 pixels fall in the same places.
