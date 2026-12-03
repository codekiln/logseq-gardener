## Context

Logseq's "Toggle TODO" shortcut runs [`cycle-todo!` in `src/main/frontend/handler/editor.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L757). When blocks are selected it calls [`cycle-todos!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L745), which runs `set-marker` once for each selected block that has text, inside one transaction. Each block moves from the marker it has.

`lsg.cycleTask` moves the block at one position. `GardenIndex::next_task_state` plans the replacement in the block's first line, and the server sends it as `workspace/applyEdit`. The main spec `language-server` holds the requirement "Move a block to its next task state".

## Goals / Non-Goals

**Goals:**

- One run of the command moves every block of a selection of lines, each from its own marker.
- One undo in the editor takes the whole change back.
- A client that sends a `position` sees no change.

**Non-Goals:**

- Write `CLOCK:` lines. A later change can add them for gardens that track time.
- Set a named marker on a selection.

## Decisions

### The same command takes a range

The argument of `lsg.cycleTask` holds `textDocument` and either `position` or `range`. An editor then binds one command to a key in normal mode and in visual mode. A second command was the alternative, and it would give editors two names for one action.

### A range takes the blocks that have a line in it

A Neovim selection is a run of lines. The index takes each block that has a line of its own between the first and the last line of the range, where a block's own lines end before its first nested block. A selection of a block's first line or of one of its property lines moves that block alone, and a selection that runs on over its nested blocks moves them too. A range that ends at the start of a line ends on the line before, which is how an editor sends whole lines.

### Blocks that a position is refused for stay as they are

`cycle-todos!` skips a block without text. In a range the index leaves out a block whose first line is empty, a property, or the start of a code block, a quote, a table or an Org block. It also leaves out a block whose step writes a `CLOCK:` line in Logseq while the garden tracks time, and counts those, so the server can say why some selected tasks did not change. A range in which no block changes is refused with a reason, as a position is.

### One request with one edit for each block

The server sends one `workspace/applyEdit` whose text document edit holds a replacement for each block. Neovim applies the edits of one request as one undo step. The answer holds `steps`, with `from`, `to` and `title` for each block that changed, `clocked` and `title`. The title of one step is that step's title, and the title of several is `Move 4 blocks to their next task state`.

## Risks / Trade-offs

- [A selection that ends inside a block with many nested blocks moves only the nested blocks whose lines are selected] → The how-to says that a nested block changes only when one of its own lines is selected.
- [In a garden with Logseq's default settings, a range moves only the blocks that get `TODO` or `LATER` and the ones that lose `DONE`] → The server says how many blocks it left, and names the key that turns time tracking off.

## Resolved Questions

### 1 - What does the answer to a range hold?

`steps`, `clocked` and `title`. The answer to a `position` keeps `from`, `to` and `title`.

### 2 - What does Neovim show with codekiln's configuration?

In headless Neovim 0.12 with codekiln's LazyVim configuration, a release build and the `:LsgTask` command from the how-to, `:14,20LsgTask` in a copy of the fixture garden with the encode garden's two task settings changed `- TODO Plan the orchard` to `DOING`, `- DOING Sow` to `DONE`, `- DONE Reap` to no marker, `- Rest` to `TODO` and `- WAITING for rain` to `TODO`, and left the empty bullet, within 5 ms. Neovim showed `Workspace edit Move 5 blocks to their next task state`, and one `u` brought every line back. With the nested lines selected in visual mode, a key mapped to `:LsgTask<cr>` changed those blocks alone, and with the property line selected it changed the block the property belongs to. A range that held only the empty bullet showed `lsg lsp changed no task marker: no block in the range holds text to mark.`

### 3 - How long does a request take on the encode garden?

With a release build on codekiln's encode garden, 2,000 requests on ranges of ten lines in random pages took 0.25 ms at the 95th percentile, and 2,000 requests on whole pages took 0.31 ms. The page with the most lines, 1,602 lines and 1,500 blocks that change, took 7.3 ms. The epic's target is 100 ms.

## Open Questions

None.
