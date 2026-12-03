## Context

Logseq offers `A`, `B` and `C` in its slash menu: [the priority commands in `src/main/frontend/commands.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L271) run [the `:editor/set-priority` step](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L599), which calls [`add-or-update-priority` in `src/main/frontend/util/priority.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/priority.cljs). That function skips a heading block's `#` marks and a task marker with the white space after it, then replaces an `[#A]`, `[#B]` or `[#C]` and one white space there with the new priority and a space, or inserts the new priority and a space when there is none. Logseq 0.10.15 binds no keyboard shortcut to a priority.

`lsg.cycleTask` already finds a block's first line of text, after the bullet and the `#` marks, for the block at a position and for every block of a range, and refuses a block whose first line holds no text to mark.

## Goals / Non-Goals

**Goals:**

- One command sets the priority of the block under the cursor, or of every block of a range of lines, where Logseq writes it.
- One undo takes the change back.

**Non-Goals:**

- Take a priority away. Logseq 0.10.15 offers no command for it, and deleting `[#A]` by hand is one `daW`.

## Decisions

### A command with the letter as an argument

`lsg.setPriority` is a `workspace/executeCommand` command whose one argument holds `textDocument`, `position` or `range`, as `lsg.cycleTask` takes them, and `priority`. One Neovim command, `:LsgPriority A`, covers the three letters, and a key per letter stays a one-line mapping. A code action per letter was the alternative: it adds three entries to the code action menu of every block.

### The SDK plans the edit

`GardenIndex::set_priority` and `GardenIndex::set_priorities` in `index/priorities.rs` answer with the priority each block had, the one it gets and one replacement in its first line. They find the first line of text with the function `task_markers.rs` uses, so both commands refuse the same blocks.

### The priority goes after the task marker

The replacement starts after the `#` marks, the task marker and the white space after the marker. An `[#A]`, `[#B]` or `[#C]` there, with one white space after it, is replaced. Otherwise the priority and a space are inserted. A priority written later in the line stays as it is, as Logseq leaves it. A marker at the end of the line, as in `- TODO`, gets a space and the priority after it.

### A block that already has the priority stays

The plan leaves out a block whose priority is the one asked for. When no block changes, the server answers with an error and a warning, as `lsg.cycleTask` does for a range in which no block changes.

## What Neovim showed

With codekiln's Neovim configuration and a release build of this branch, `lsg.setPriority` with `B` on `	- TODO fill out with a conceptual overview…` in `pages/Order___First.md` of the encode garden wrote `	- TODO [#B] fill out with…`, and later runs with `C` and `A` replaced the priority in place. Over 20 requests the median was 2.9 ms and the 95th percentile 4.5 ms. `mise run lsp:nvim-check` ran `:LsgPriority B` on `- TODO Ideas` and `:14,16LsgPriority a` on three blocks with the documented configuration.

## Risks / Trade-offs

- [Logseq's own `add-or-update-priority` takes the last marker word it finds in the block, so `- TODO read about DONE tasks` gets the priority after `DONE`] → The index reads the marker at the start of the line only, as Logseq's parser reads a task, and writes `- TODO [#A] read about DONE tasks`.

## Resolved Questions

### 1 - Which priorities does the command write?

`A`, `B` and `C`, the three Logseq's pattern reads.

### 2 - What happens to a block that already has the priority asked for?

It stays as it is, and the answer leaves it out.
