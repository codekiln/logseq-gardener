## Context

The live view keeps a block selection in the browser, a list of the outline's block elements in page order ([Issue #2272](https://github.com/codekiln/logseq-gardener/issues/2272)). Backspace removes the selection with one `remove` edit whose `lines` name every selected block after the first. The block editor's `Mod+Enter` sends the `cycle` action with the editor's text, and `lsg lsp` plans the block's next marker over that text with `GardenIndex::next_task_state_in` ([PR #2276](https://github.com/codekiln/logseq-gardener/pull/2276)).

Logseq 0.10.15's `cycle-todo!` runs `cycle-todos!` when blocks are selected ([`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L745-L772)). `cycle-todos!` takes each selected block, skips one whose content is empty, and runs `set-marker` on the rest in one outliner transaction. `set-marker` calls `cycle-marker` with the block's own marker, so each block moves on from where it is.

## Goals / Non-Goals

**Goals:**

- `Mod+Enter` on a selection cycles each selected block as Logseq does, under each preferred workflow, with the `CLOCK:` line while the garden tracks time.
- The change is one `workspace/applyEdit`, so one undo in Neovim or the browser brings every block back.
- The selection stays on the same blocks.

**Non-Goals:**

- Cycling blocks in an embed or a query result, which the selection doesn't hold.
- Other selection keys Logseq has, such as `Mod+Shift+A` to select all blocks.

## Decisions

### `cycle` with `lines` names the selected blocks

The browser sends the `cycle` action with the first selected block's line as `line` and the others as `lines`, as `remove` does. A `cycle` request with `lines`, even an empty list, acts on the selection and ignores `content`; without `lines`, it is the block editor's `cycle` as before. One action name keeps the request close to Logseq's code, where one command, `cycle-todo!`, chooses between the selection and the edited block.

Alternative: send the first and the last line, as Tab does with `last`. Tab moves the top-level blocks of a run, so a range is enough there. Logseq cycles exactly the selected blocks, children included, and a collapsed block's hidden children are not selected, so the server would have to guess which blocks the browser shows. The list of lines says it exactly.

### The server plans each block over the shown version's text

`lsg lsp` plans each block with `next_task_state_in` over the text of the version the browser names, the planner the block editor uses, and applies every step's edits from the end of the text backward, as one change. Each step writes only inside its own block, the marker on the bullet's line and the `CLOCK:` line in its logbook, so the steps never overlap. A line that starts no block makes the edit `stale`, as it does for `remove`.

A block whose own lines are all blank is skipped, as Logseq skips a block with empty content. Logseq's content is the block's text as the file writes it, properties included, so a block that holds only `id::` is marked. Any other block is marked as the block editor marks it, so a block that opens a code fence gets the marker before the fence, as Logseq's `cycle-marker` writes it. `GardenIndex::next_task_states`, which Neovim's visual `\t` uses, skips that block instead; Neovim keeps that rule, since it marks a range and not a selection.

When no selected block changes, the server answers `landed` and asks Neovim for nothing, as a move with nowhere to go does.

### The selection finds its blocks again by path

A marker change and a new `CLOCK:` line keep every block's place in the outline, but the `CLOCK:` lines move the lines of the blocks after them. The browser records each selected block's path before it sends the request, and selects the blocks at those paths once the page is drawn at the new version, as a redraw from Neovim does.

## Risks / Trade-offs

- [The person types in Neovim after selecting, then presses `Mod+Enter`] → The request names the shown version, the server refuses it as `stale`, and the browser reports it beside the first selected block and keeps the selection, as a stale delete does.
- [A selection of only empty blocks] → Nothing changes and nothing is reported, as in Logseq.
