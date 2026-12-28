## Context

Logseq 0.10.15 moves a repeating task forward only in [`check`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L708-L718), the function behind a click on a task's checkbox. When the block is `repeated?`, `check` calls [`update-timestamps-content!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L676-L706) in place of writing `DONE`. That function replaces each repeating `SCHEDULED:` and `DEADLINE:` date with [`next-timestamp-text`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repeated.cljs#L84-L108), writes `TODO` for `DOING` and `LATER` for `NOW`, closes an open clock line, and inserts `* State "DONE" from "<marker>" [yyyy-MM-dd E HH:mm]` into the `:LOGBOOK:` drawer. `cycle-todo!` (`mod+enter`) and the `/DONE` command go through `cycle-marker` and `set-marker`, which never look at the date. In `lsg`, `lsg.toggleTaskDone` is the checkbox and `lsg.cycleTask` is `mod+enter`.

## Goals / Non-Goals

**Goals:**

- `\d` on a repeating task writes what a checkbox click writes in Logseq, for the `+`, `.+` and `++` repeaters with `h`, `d`, `w`, `m` and `y`.

**Non-Goals:**

- Repeating on `\t` or `/done`. Logseq doesn't, and a person who wants the task to come back presses `\d`.
- Org-mode files, which `lsg` doesn't edit.

## Decisions

**The repeat lives in the index's checkbox step.** The edit writes to the file, so it belongs in Rust, as [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md) asks. No new command or key is needed: `\d` already is the checkbox.

**Follow `next-timestamp-text` step by step.** `+` adds one step. `.+` adds steps until the date is after now, starting from the date with its time, or midnight without one. `++` keeps a date that is still after now and otherwise adds one step, which differs from Org mode's `++`; Logseq's behavior wins. A month step keeps the day of the month, or takes the month's last day, as `cljs-time` does, and `.+` repeats from the shortened day, as Logseq's loop does.

**Write the date as Logseq writes it.** Logseq rebuilds the old text from the parsed date and replaces it with the new text, so the result is always `yyyy-MM-dd EEE`, then `HH:MM` when the date has a time, then the repeater. `lsg` writes the same form. A date whose text Logseq's rebuild would not match, such as one with a wrong weekday, is a case where Logseq silently leaves the date; `lsg` moves it, which is what the person meant. A planning date with other text inside the brackets, such as a time range or a warning period, is not read as repeating, and the task gets `DONE` as before.

**The logbook line is written whatever the time-tracking setting.** `update-timestamps-content!` closes the clock and writes the State line without checking `:feature/enable-timetracking?`, so `lsg` does too.

**The title says the task repeats.** The step's marker stays open, so `Mark as TODO` would mislead. The title reads `Mark as DONE and repeat on 2026-12-29 Tue`, and a range titled by its first step says `Mark <count> blocks as DONE`.

## Risks / Trade-offs

- [A person presses `\t` on a repeating task and expects it to come back] → Lesson 08, the How-To and the audit say that only `\d` repeats, as only the checkbox does in Logseq.
