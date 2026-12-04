## Context

`GardenIndex::summary_at` gives hover its answer: the range of the link, tag, embed or block reference at the cursor and a summary of the page or block it names. A planning date such as `<2026-12-04 Fri>` after `SCHEDULED: ` holds no occurrence, so hover there answers null. Go to definition and find references already read the planning date at an offset with `planning_date_at` in `planning_dates.rs` ([PR #789](https://github.com/codekiln/logseq-gardener/pull/789), [PR #800](https://github.com/codekiln/logseq-gardener/pull/800)) and treat it as a link to the journal of its day.

## Goals / Non-Goals

**Goals:**

- `K` on a planning date shows what `K` on a link to that day's journal shows.

**Non-Goals:**

- Hover on a date written in a block's text, such as `- Note SCHEDULED: <2026-12-04 Fri>`, which Logseq does not schedule.
- Showing the task's repeater or time in the hover.

## Decisions

### The day's journal summary

At an offset inside no occurrence, `summary_at` asks `planning_date_at` for a planning date there. When one is found, the answer is the date's range from `<` through `>` and `page_summary` of the journal title of its date. That is the summary hover shows on a `[[Dec 4th, 2026]]` link, so the two answers stay the same: the title, the reference count, which includes the day's planning dates, and the journal's first lines, or the file go to definition opens for a day without a journal.

### The date's range

The range covers the whole date, so Neovim highlights the same text `gd` and `gr` answer for. The offset counts from `<` through `>` and just after `>`, as it does for go to definition.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a copy of the LSP fixture garden with `journals/2026_12_04.md` holding `- A Friday.`, a page holding `[[Dec 4th, 2026]]`, and a page holding `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>` and `  DEADLINE: <2026-12-09 Wed>`:

- `vim.lsp.buf.hover()` on the first date opened a float with `**Dec 4th, 2026**`, `2 references` and `- A Friday.` below a rule.
- A hover request on `<2026-12-09 Wed>` answered with the sentence naming `journals/2026_12_09.md` and `1 reference`, and one on `DEADLINE` answered null.

The dotfiles need no change.

On the encode garden, with an unsaved buffer holding `  SCHEDULED: <2026-12-03 Thu>`, 50 hover requests on the date took 15 ms at the median and 16 ms at the 95th percentile, most of it counting the references of the journal.

## Risks / Trade-offs

- [The summary counts the planning date under the cursor among the journal's references] → The count is the one `K` on a link to the journal shows, and `gr` on the date lists the same places.

## Resolved Questions

### 1 - Should the hover name the task the date belongs to?

No. The cursor is already on that task, and the journal's summary tells the reader what else is on that day.

## Open Questions

None.
