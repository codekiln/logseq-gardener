## Context

`lsg lsp` answers `textDocument/references` on a page from the occurrences the parser keeps: links, tags, embeds and page names in property values. A planning line holds none of those, so the tasks scheduled for a day are missing from the references of its journal. Since [PR #789 — go to definition on a planning date opens that day's journal](https://github.com/codekiln/logseq-gardener/pull/789), `planning_dates.rs` finds the planning dates of a text: the `<…>` after `SCHEDULED: ` or `DEADLINE: ` at the start of a line that is not a bullet, outside a fenced code block.

Logseq 0.10.15 shows the tasks scheduled or due on today's journal under "SCHEDULED AND DEADLINE" ([`scheduled_deadlines.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/scheduled_deadlines.cljs)). Its query, [`get-date-scheduled-or-deadlines`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1285-L1318), takes dates from today through `:scheduled/future-days` ahead, leaves out DONE and CANCELED tasks, and keeps a repeating task whose date has passed. It runs on today's journal only.

## Goals / Non-Goals

**Goals:**

- `gr` on any journal in Neovim lists the planning dates of its day with the links to it.
- `gr` on a link to a journal lists the same.

**Non-Goals:**

- Logseq's agenda: the days ahead through `:scheduled/future-days`, and repeating tasks whose date has passed.
- `gr` on a planning date itself as the references of its day.

## Decisions

### Exact day, any state

A planning date counts when its `yyyy-MM-dd` date is the journal's day. A DONE or CANCELED task still names the day, and find references lists places that name a page, so the task's state does not matter. Logseq's agenda answers another question, what is due soon, and a window of days would make `gr` on one journal list dates of other days.

### Keep planning dates in the index

Each indexed document keeps its dated planning dates, read once when the document is parsed. A request for a journal's references then reads a short list per document. Scanning every document's text on each request, as go to definition does for one document, would read the whole garden for one `gr`. Most documents hold no planning date, so the lists add little memory.

### Merge into path and source order

The planning dates join the links, and the list is sorted again by path and range, so a page that holds both appears once in source order.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a copy of the LSP fixture garden with `journals/2026_12_04.md` and a page holding `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>`, `  DEADLINE: <2026-12-04 Fri>` under a DONE task and `  DEADLINE: <2026-12-09 Wed>`, a references request in the journal's text answered in 5 ms with the two dates of 2026-12-04. `vim.lsp.buf.references()` filled the quickfix list with the journal's first line and those two planning lines. The dotfiles need no change.

On the encode garden, 50 references requests on `journals/2026_12_03.md`, which 439 places link to, took 20 ms at the median and 22 ms at the 95th percentile.

## Risks / Trade-offs

- [The hover of a journal link counts planning dates as references] → The count matches what `gr` lists.
- [A date that does not read as `yyyy-MM-dd` is left out] → Logseq writes that form; another form is text Logseq does not schedule.

## Resolved Questions

### 1 - Should the list follow Logseq's agenda window?

No. The agenda shows what is due soon on today's journal. Find references lists what names a page, so it keeps to the journal's own day on every journal.

## Open Questions

None.
