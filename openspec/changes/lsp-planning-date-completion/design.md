## Context

Logseq 0.10.15 writes a planning date with [`timestamp->text` in `handler/repeated.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repeated.cljs#L39): the date in [`custom-formatter`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repeated.cljs#L9), `yyyy-MM-dd EEE`, then a time such as `10:00` and a repeater such as `.+1d` when they are set. The line goes under the block's first line as `SCHEDULED: <…>` or `DEADLINE: <…>`.

`lsg lsp` already completes page names, blocks, properties and asset files from the text of the cursor's line, and offers today's journal after `[[today` by the local date.

## Goals / Non-Goals

**Goals:**

- Pick a scheduled or deadline date in Neovim and get the text Logseq's date picker writes.

**Non-Goals:**

- Complete a time or a repeater. Both are short and have no single default.
- Add `SCHEDULED:` or `DEADLINE:` lines. Typing the keyword is quicker than a command, and the date is the part that needs help.

## Decisions

### The context is a line that starts with the keyword

Logseq reads a planning line only on a line of the block after its first line. A bullet line that starts `SCHEDULED: <` is the block's text, so it gets no date. The keywords match in capitals only, as Logseq writes them.

### Two weeks from today

A task is most often scheduled within days. Fourteen days fit in one menu and cover the next two of each weekday. A date further away is typed as `yyyy-MM-dd`, and the item adds its weekday.

### A time or a repeater stays

Picking a date replaces the typed text, the rest of the date and its weekday. It also replaces the `>` when nothing else is written before it, so an editor that pairs `<` with `>` ends with one `>`. When a time or a repeater follows the weekday, the item writes the date and weekday only.

### The list is always incomplete

A typed date outside the two weeks becomes a candidate only once it reads as `yyyy-MM-dd`, so the server marks the list incomplete and the editor asks again as the text grows, as it does for page names.

## What Neovim showed

In headless Neovim with codekiln's LazyVim configuration and a release build of this branch, on a copy of the LSP fixture garden, typing `<` after `  SCHEDULED: ` under `- TODO Sow the beans` opened the `blink.cmp` menu with `2026-12-03 Thu` marked `today`, `2026-12-04 Fri` marked `tomorrow`, then `2026-12-05 Sat` and `2026-12-06 Sun`, ahead of the buffer's words. Accepting the first item left the line `  SCHEDULED: <2026-12-03 Thu>`. The dotfiles need no change.

On the encode garden, 50 requests each took 0.08 ms at the median and 0.13 ms at the 95th percentile for an empty date with 14 items, and 0.03 ms at the median for a typed date and for `fr`.

## Risks / Trade-offs

- [`<` is now a trigger character everywhere in a garden] → Completion answers an empty list outside a planning line, the same as for `(` in prose.
- [A date that is partly typed beyond the two weeks shows no item until it is whole] → The weekday is the part that is hard to get right, and the whole date gets it.

## Resolved Questions

### 1 - Which days come first?

Today, then tomorrow, then each day after, in order, as `[[today` and `[[tomorrow` mark them.

### 2 - Does a past date get offered?

Only when typed: `yes` offers yesterday, and a typed date offers that date. Logseq accepts a past date, and a late task is often rescheduled to one.

## Open Questions

None.
