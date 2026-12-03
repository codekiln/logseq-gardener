## Context

Logseq binds "Toggle TODO" to `mod+enter`: [`:editor/cycle-todo` in `src/main/frontend/modules/shortcut/config.cljs` at 0.10.15](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/modules/shortcut/config.cljs#L270) runs [`cycle-todo!` in `src/main/frontend/handler/editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L757). The next marker comes from [`cycle-marker-state` in `src/main/frontend/util/marker.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/marker.cljs#L40): `TODO` to `DOING`, `DOING` to `DONE`, `LATER` to `NOW`, `NOW` to `DONE`, `DONE` to no marker, and anything else to `LATER` or `TODO` by the preferred workflow. [`add-or-update-marker`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/marker.cljs#L14) writes the marker after a heading block's `#` marks.

[`get-preferred-workflow` in `src/main/frontend/state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L493) reads `:preferred-workflow` from `config.edn`: a name that holds `now` or `NOW` is the `LATER` and `NOW` workflow, any other name is the `TODO` and `DOING` workflow, and no key is the `LATER` and `NOW` workflow.

When a block is saved with a new marker, [`with-marker-time` in `handler/editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256) writes a `CLOCK:` line into the block's `:LOGBOOK:` drawer for the steps `TODO` to `DOING`, `LATER` to `NOW`, and `DOING` or `NOW` to `DONE`. It does so unless `config.edn` sets `:feature/enable-timetracking? false`, as [`enable-timetracking?` in `state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L599) reads it. codekiln's encode garden sets `:preferred-workflow :todo` and `:feature/enable-timetracking? false`.

The server already has a command that edits the block at a position: `lsg.blockReference` takes a text document position and sends `workspace/applyEdit`.

## Goals / Non-Goals

**Goals:**

- One command moves the block under the cursor to its next task state, with the markers and the order Logseq uses.
- The edit touches the marker alone, so one undo takes it back.

**Non-Goals:**

- Write `CLOCK:` lines. A later change can add them for gardens that track time.
- Move every block of a visual selection, as Logseq's `cycle-todos!` does for selected blocks.
- Set a named marker or a priority.

## Decisions

### A command, run from a key

Logseq offers the cycle as a keyboard shortcut. `lsg.cycleTask` is a `workspace/executeCommand` command that takes a text document position, as `lsg.blockReference` does, so one key in Neovim runs it. A code action was the alternative: it needs no configuration, and it costs two more key presses for each step and adds an entry to the code action menu of every block.

### The SDK plans the edit

`GardenIndex::next_task_state` in `index/task_markers.rs` takes a path and an offset and answers with the marker the block has, the marker it gets and one replacement in the block's first line. The server turns the replacement into a `workspace/applyEdit` request with the buffer's version when the document is open, through the function `lsg.blockReference` uses for an id line.

### A marker is a word before white space

Logseq's `marker-pattern` finds `TODO` at the start of `TODOs for the week`, while its parser reads that block as text. The index reads a marker as the parser does: one of Logseq's ten marker words followed by white space or the end of the line. The edit replaces the marker and one white space after it, as the pattern does.

### Steps that need a clock line are refused

While the garden tracks time, an edit that wrote `DOING` without a `CLOCK:` line would leave the block as Logseq never writes it. The command changes nothing for those steps and sends a `window/showMessage` warning that names the `config.edn` key. The other steps, to `TODO` or `LATER` and from `DONE` to no marker, write no clock line in Logseq and work in every garden.

### Blocks without a first line of text are refused

`cycle-todos!` skips a block without text. A block whose first line is a property, or that opens with a code block, a quote, a table or an Org block, has no title line where a marker reads as a task, so the command refuses those as well.

## Risks / Trade-offs

- [A garden with Logseq's default settings gets only the first and the last step] → The warning names the key that turns time tracking off, and the how-to says so.
- [The marker after `WAITING` or `CANCELED` is the first of the cycle, which replaces the word] → Logseq does the same.

## Resolved Questions

### 1 - Which marker does a block without one get?

`LATER`, unless `:preferred-workflow` names a workflow without `now`, as Logseq reads the key.

### 2 - Where does the marker go in a heading block?

After the `#` marks, as in `- ## TODO Plans`.

### 3 - What does Neovim show with codekiln's configuration?

In headless Neovim 0.12 with codekiln's LazyVim configuration, a release build and the `:LsgTask` command from the how-to, four runs on `- Pear tart` in a copy of the fixture garden with the encode garden's two task settings wrote `- TODO Pear tart`, `- DOING Pear tart`, `- DONE Pear tart` and `- Pear tart`, with the cursor on the block's property line. Each line changed within 7 ms. `- ## Ideas` became `- ## TODO Ideas`. Neovim showed `Workspace edit Mark as TODO` for each edit, and with the cursor in the page properties it showed `lsg lsp changed no task marker: the cursor is in no block.` The dotfiles have no `:LsgTask` command yet.

### 4 - How long does a request take on the encode garden?

On codekiln's encode garden, which holds 143,890 blocks with text, 2,000 requests on random blocks took 0.75 ms at the 95th percentile with a release build. The epic's target is 100 ms.

## Open Questions

None.
