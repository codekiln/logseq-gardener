## Context

Since [PR #926 — complete Logseq's / commands that change the block, such as /TODO, /A and /h2](https://github.com/codekiln/logseq-gardener/pull/926), `lsg lsp` answers completion after a `/` with the commands that change the block. The SDK cuts the typed `/…` out of the buffer's text, plans an edit on the block that holds it, and the server sends the edit as `additionalTextEdits`. Completion after `SCHEDULED: <` and `DEADLINE: <` already offers dates written as Logseq writes them, such as `2026-12-04 Fri`.

In Logseq 0.10.15, `/Scheduled` and `/Deadline` remove the typed command and open a date picker ([`commands-map`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L262-L269)), and refuse a block with no text ([`:editor/show-date-picker`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/commands.cljs#L694-L703)). The picker starts on today. Choosing a date removes the block's line with that keyword and writes a new one after the block's first line ([`set-block-timestamp!`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/editor.cljs#L924-L939), [`add-timestamp` and `remove-timestamp`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/text.cljs#L35-L59)).

## Goals / Non-Goals

**Goals:**

- `/sched` and `/dead` in Neovim write the planning line as Logseq writes it, with no change to codekiln's configuration.

**Non-Goals:**

- A date picker, a time or a repeater. The written line has today's date, and completion inside `<…>` offers the other days.

## Decisions

### Write today's date

A completion item cannot ask for a date before it writes. Logseq's picker starts on today, and pressing Enter in it writes today, so the item writes today's date. To choose another day the writer moves into the `<…>`, where completion offers the next 14 days.

### Change the date in a line the block already has

Logseq removes the block's line with the keyword and writes a new line after the first line. Logseq itself writes that line after the first line, so in nearly every file the two lines are in the same place. The SDK changes the date in the existing line where it is, which keeps the edit to one line. Only the block's own lines count: a nested block's planning line belongs to that block.

### Leave the commands out on a first line with no text

Logseq warns "Please add some content first." on an empty block. The completion leaves `Scheduled` and `Deadline` out when the first line of the block has no text once the typed command is removed. A block whose first line is empty and whose later lines have text is left out as well, a case Logseq would accept.

### Show the written line as the item's detail

An item's `detail` was the first line of what it writes. The new line starts with a line break, so `detail` is now the first written line that has text, `SCHEDULED: <2026-12-05 Sat>`.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and `blink.cmp`, a release build of this branch, on an unsaved page of the encode garden on 2026-12-05:

- After `- buy pears /sched` the menu listed `Scheduled` first, with the detail `SCHEDULED: <2026-12-05 Sat>`. Accepting it gave `- buy pears ` and then `  SCHEDULED: <2026-12-05 Sat>`, still in insert mode.
- After `- buy pears /dead` above `  DEADLINE: <2020-01-01 Wed>`, accepting `Deadline` changed that line to `  DEADLINE: <2026-12-05 Sat>`.
- On a nested block `\t- buy pears`, accepting `Scheduled` wrote `\t  SCHEDULED: <2026-12-05 Sat>` below it.
- After `- /sched` the menu held no `Scheduled`.
- No file was written.

On the encode garden, 50 completion requests after `/sched` took 0.06 ms at the median and 0.10 ms at the 95th percentile on a one-line page, and 3.01 ms and 3.55 ms at the end of the garden's largest page.

## Risks / Trade-offs

- [A space typed after the command on the first line, as in `- buy /sched pears`, stays on the first line] → Logseq trims the block's text on save; the extra space is harmless in Markdown.

## Resolved Questions

### 1 - Should the item write a date at all, or stop at `SCHEDULED: <` so completion offers the dates?

It writes today's date. An unfinished `SCHEDULED: <` is no planning line to Logseq if the writer leaves it, and today is what Logseq's picker writes when the writer accepts it at once.

## Open Questions

None.
