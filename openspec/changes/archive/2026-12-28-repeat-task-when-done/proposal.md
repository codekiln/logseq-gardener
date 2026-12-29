## Why

A task that comes back, such as `- LATER Water plants` with `SCHEDULED: <2026-12-22 Tue .+3d>`, stays open in Logseq when its checkbox is clicked: the date moves forward and the logbook records that the task was done. In Neovim with `lsg`, `\d` writes `DONE` and leaves the date, so the task never comes back. [Issue #1338 · Move a repeating task's date forward when it is marked done, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1338) asks for Logseq's behavior.

## What Changes

- A checkbox click that `lsg.toggleTaskDone` plans, on a task whose `SCHEDULED:` or `DEADLINE:` date has a repeater, keeps the task open as Logseq 0.10.15 does: each repeating date moves forward, `DOING` goes back to `TODO` and `NOW` to `LATER`, an open `CLOCK:` line closes, and the logbook records `* State "DONE" from "<marker>" [<now>]`.
- The step's title reads `Mark as DONE and repeat on <date>`, and a range counts the repeating task among those it checks.
- `\d` and `:Lsg done` get the behavior with no change to the plugin. `\t` and `/done` keep writing `DONE`, as Logseq's `mod+enter` and `/DONE` do.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the plan for a click on a task's checkbox moves a repeating task forward.

## Impact

- `crates/logseq-gardener-sdk/src/index/repeating_tasks.rs` reads repeaters and plans the repeat; `task_markers.rs` uses it in the checkbox step, and `logbook.rs` gains an edit that adds any line to a logbook.
- `tests/lsp_task_done.rs` checks the repeat end to end.
- The audit page `lsg/Ref/Logseq-Desktop-in-Neovim/Tasks`, the How-To for editing in Neovim, the Neovim Cheat Sheet, the `\d` keymap page, `doc/lsg.txt` and book lesson 08 describe it.
