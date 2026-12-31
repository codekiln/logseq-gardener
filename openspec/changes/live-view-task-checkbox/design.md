## Decision

The browser enables the checkbox of each task in the page's own outline and, on a click, posts the block's line and the page version to a new route, `POST /_lsg/live/check`. `lsg lsp` plans the click with `GardenIndex::toggle_task_done`, the planner behind `:Lsg done`, sends the edits to the editor that made the page's latest version with `workspace/applyEdit`, and confirms the click from that editor's next change, as it confirms a text edit. The published site keeps its checkboxes disabled. Nothing here waits on codekiln.

## Context

The live view draws each page from the Neovim buffer and lets the person edit a block's text in the browser ([Issue #1905](https://github.com/codekiln/logseq-gardener/issues/1905)). An edit names the block's first line and the page version the browser drew; `lsg lsp` refuses an older version as `stale`, sends `workspace/applyEdit` to the editor behind the version, and reports `landed` only when that editor's next change holds the sent text.

The renderer in `crates/logseq-gardener-sdk/src/site/render.rs` writes every task checkbox with `disabled`, for the published site and the live view alike. `:Lsg done` runs `lsg.toggleTaskDone`, which calls `GardenIndex::toggle_task_done` to plan Logseq's checkbox click: `DONE` for an open task, the garden's first marker for a `DONE` task, the open `CLOCK:` line closed while the garden tracks time, and a repeating task's dates moved ([Issue #1337](https://github.com/codekiln/logseq-gardener/issues/1337)).

Logseq 0.10.15 draws a checkbox before a `NOW`, `LATER`, `DOING`, `IN-PROGRESS`, `TODO`, `WAIT` or `WAITING` task, checked for `DONE`, and calls `editor-handler/check` or `editor-handler/uncheck` on a change ([`block-checkbox` in block.cljs](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1829-L1848)).

## Goals / Non-Goals

**Goals:**

- A person ticks off the day's tasks in the browser, and the buffer changes as `:Lsg done` would change it.
- Neovim and the browser write the same text for the same click.
- A click that doesn't land says why, beside its block.

**Non-Goals:**

- Clickable checkboxes on the published site, which has no buffer to write to.
- The marker switch (`TODO` ⇄ `DOING`) and the other task controls Logseq draws; each can follow the same route later.
- Checkboxes in embedded blocks, block references and query results, whose blocks belong to other pages.

## Decisions

### The browser enables the checkboxes, and the renderer stays as it is

After each redraw, the live view's script removes `disabled` from each `input.task-checkbox` whose nearest list item is a block of the page's own outline, the `li` with `data-lsg-line`. The renderer keeps writing `disabled`, so the published site needs no change and a page drawn before the script runs shows no control that does nothing.

Alternative considered: a renderer option that writes the checkbox enabled in the live view. Rejected: the live view already marks its own blocks in the browser, and the option would thread a live-only flag through the published renderer.

### A route of its own, planned in `lsg lsp`

The click posts `{source, line, version}` to `/_lsg/live/check`, with the view's token, and carries no text. In `lsg lsp`, the main loop finds the editor behind the version exactly as an edit does, refuses an older version as `stale`, and plans the click with `toggle_task_done` at the block's first line. This follows the row "an action that writes to the file" in `.claude/rules/logseq-to-lazyvim.md`: the edit lives in Rust, so every editor gets the same text.

The planner reads the garden index's copy of the page. The index holds the text of the editor that changed the page last, which is the editor the click goes to; when the two differ, `lsg lsp` answers `stale` rather than plan from text the person can't see.

Alternative considered: send the click as a text edit from the browser, with the new marker written in. Rejected: the browser would have to repeat Logseq's rules for `CLOCK:` lines, repeating dates and the garden's workflow, and would drift from `:Lsg done`.

Alternative considered: add the click as a kind of edit on `/_lsg/live/edit`. Rejected: a click has no text, and a route of its own keeps the change apart from the block editor, which other work is changing at the same time.

### Confirm it as a text edit is confirmed

`lsg lsp` applies the planned edits to its copy of the buffer to learn the block's text after the click, and waits for the editor's next change as for a text edit: `landed` when the block at the followed line holds that text, `stale` when it doesn't, `refused` when the editor answers that it did not apply the edit, and `timeout` after 2 seconds. The edits stay inside the block's own lines, since a `CLOCK:` line and a repeating task's dates are continuation lines of the block, so following the block's first line is enough. A landed click redraws from Neovim's change like any other.

A block whose marker has no checkbox, such as `CANCELED`, is refused by the planner; the browser never sends one, because the renderer draws no checkbox there.

### The checkbox shows the click until the answer comes

The browser leaves the box as the person clicked it and makes it read-only until the answer arrives. A landed click needs nothing more, because the redraw from Neovim's change follows. For any other result the browser puts the box back as it was and shows the reason beside the block, with the reasons a text edit uses.

The block editor already ignores clicks on an `input`, so a click on the checkbox does not open it.

The integration tests in `tests/lsp_live_view.rs` cover the route: checking, unchecking, a running clock, an older version, a block that is not a task and a missing token. The browser's part, enabling the boxes and putting a box back, was checked by hand in headless LazyVim with a browser on a copy of logseq-encode-garden.

### Logseq parity rule

This change decides no page that `lsg` knows, so the page cases of `.claude/rules/logseq-parity.md` don't apply. The behavior follows Logseq 0.10.15's `check` and `uncheck` through the existing planner.

## Risks / Trade-offs

- [A checkbox in a block reference or embed sits inside an outline block] → The script enables a checkbox only when its nearest list item is the outline block itself, so an embedded task stays disabled.
- [The index and the buffer disagree, as while another editor holds the page] → `lsg lsp` answers `stale` and sends no edit.
- [Two quick clicks on one box] → The box is read-only while the first click waits; the second click after the redraw names the new page version.

## Migration Plan

None: the route is new and the published site is unchanged.

## Open Questions

None.
