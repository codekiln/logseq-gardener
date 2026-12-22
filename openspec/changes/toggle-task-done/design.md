## Context

`\t` runs `lsg.cycleTask`, which follows Logseq's "Toggle TODO" cycle: `TODO`, `DOING`, `DONE`, no marker. Logseq also draws a checkbox before each open task and each `DONE` task. A click on it runs `check` or `uncheck` in Logseq 0.10.15's [`editor.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L708-L731): `check` replaces the marker with `DONE`, and `uncheck` replaces `DONE` with `LATER`, or `TODO` when the workflow is `:todo`. [`block-checkbox`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1829-L1848) draws an empty box for `NOW`, `LATER`, `DOING`, `IN-PROGRESS`, `TODO`, `WAIT` and `WAITING`, a checked box for `DONE`, and none for `CANCELED` or a block without a marker. The click saves the block through `with-timetracking`, so a `DOING` or `NOW` task that becomes `DONE` has its clock line closed.

## Goals / Non-Goals

**Goals:**

- One key marks the task under the cursor `DONE`, and the same key opens a `DONE` task again, as the checkbox does.
- The key works on a visual selection, as `\t` does.

**Non-Goals:**

- Repeating tasks. Logseq's `check` on a task with a `SCHEDULED` or `DEADLINE` repeater such as `.+1d` moves the date forward and keeps the task open. `\t` does not do this either; [Issue #1338 · Move a repeating task's date forward when it is marked done, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1338) tracks it for both keys.

## Decisions

**A new server command, `lsg.toggleTaskDone`, beside `lsg.cycleTask`.** The edit writes to the file, so it lives in `lsg lsp`, as [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md) asks. A separate command name lets the plugin say that an older `lsg` lacks it. The command shares the argument, the edit and the answer of `lsg.cycleTask`, and the index plans the step with the same marker and logbook code.

**`\d` and `:Lsg done`.** `d` is for done, and it sits beside `\t` for task. `\d` is free in the plugin and in LazyVim and its extras, none of which map `<localleader>d` in Markdown. Extending `\t`, for example with a count, would hide the more common action behind the less common one. The plugin's own option test, which moved today's journal to `\d`, now uses `\T`.

**A refused block gets a message, not a new marker.** Logseq draws no checkbox on a block without a marker or a `CANCELED` one, so there is nothing to click. The server refuses with a warning that says so; `\t` is the key that starts a task.

**A range finishes its open tasks first.** Logseq has no checkbox for a selection. Toggling each block on its own would reopen the finished tasks of a mixed selection, which is rarely wanted. So when any task in the range is open, only the open ones become `DONE`; when all are `DONE`, all open again. This is how a checklist's "mark all" works.

**Sync order.** The `neovim-plugin` delta modifies `The Lsg command` and `Default keys in a Logseq graph buffer` starting from the text in the `zoom-into-a-block` change, which is merged but not yet synced. Sync `zoom-into-a-block` first, then this change.

## Risks / Trade-offs

- [A person used to `\t` presses it on a `TODO` and gets `DOING`] → Book lesson 08 and the cheat sheet give `\d` for finishing a task and `\t` for starting one.
