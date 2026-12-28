## Context

`\t` runs `lsg.cycleTask`, which follows Logseq's "Toggle TODO" cycle, and `\d` runs `lsg.toggleTaskDone`, which does what a click on Logseq's checkbox does. Logseq 0.10.15 also draws [`marker-switch`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1861-L1877) beside the marker of a `NOW`, `LATER`, `TODO` or `DOING` block, outside an HTML export and a page's properties block. A click on it calls `set-marker` with the other marker of the pair: `NOW` and `LATER`, `TODO` and `DOING`. `set-marker` saves the block through `with-timetracking`, and [`with-marker-time`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L256-L284) opens a clock line for `TODO` to `DOING` and `LATER` to `NOW`, and closes it for `DOING` to `TODO` and `NOW` to `LATER`. `lsg`'s `marker_clock` already gives those four steps their clock edits.

## Goals / Non-Goals

**Goals:**

- One key puts a started task back to `TODO` or `LATER`, and the same key starts it again, as the switch does.
- The key works on a visual selection, as `\t` and `\d` do.

**Non-Goals:**

- A switch for other markers. Logseq draws none for `DONE`, `WAIT`, `WAITING`, `IN-PROGRESS` or `CANCELED`; `\t` and `\d` reach those.

## Decisions

**A new server command, `lsg.switchTask`, beside `lsg.toggleTaskDone`.** The edit writes to the file, so it lives in `lsg lsp`, as [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md) asks. A separate command name lets the plugin say that an older `lsg` lacks it. It shares the argument, the edit and the answer of the other two task commands, and the index plans it with the same marker and logbook code.

**`\T` and `:Lsg switch`.** `T` is the task key with Shift, as `\Z` steps back out of what `\z` does: `\t` moves a task forward, and `\T` puts a started task back, or starts it again. The subcommand takes the name of Logseq's `marker-switch`. `\T` is free in the plugin, in LazyVim and in its extras. Other keys were weighed: `\s` opens a link in a split, and `\n` for "now" fits only one of the two workflows. The plugin's option test, which moved today's journal to `\T`, moves it to `\J`.

**A refused block gets a message, not a new marker.** Logseq draws no switch on any other block, so there is nothing to click. The server refuses with a warning that names the four markers; `\t` is the key that starts a block with no marker.

**A range puts its started tasks back first.** Logseq has no switch for a selection. Swapping each block on its own would start the waiting tasks of a mixed selection while it stops the started ones, which is rarely wanted. So when any task in the range is `DOING` or `NOW`, only those go back; when none is started, every `TODO` and `LATER` starts. This follows the rule `\d` uses for a range.

## Risks / Trade-offs

- [A person expects `\T` to step back through the whole cycle, from `DONE` to `DOING`] → The server refuses a `DONE` block with a message naming the markers it switches, and the cheat sheet and lesson 08 describe `\T` as the switch between to do and started.
