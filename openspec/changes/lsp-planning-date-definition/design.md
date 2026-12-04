## Context

`lsg lsp` answers `textDocument/definition` from the occurrences the parser keeps: page links, tags, embeds, block references and page names in property values. A `SCHEDULED: <2026-12-04 Fri>` line holds none of those, so `gd` on its date answers null. The index already gives the journal of a date, with the file Logseq would create when there is none, for `lsg.openJournal` and for a link such as `[[Dec 4th, 2026]]`.

Logseq 0.10.15 opens a date picker when the date of a planning line is clicked: [`timestamp-cp` in `components/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2104-L2133) sets the timestamp block and shows `date-picker`. It does not open the journal. In Neovim the date is text that completion already edits, so go to definition is free to lead to the day.

## Goals / Non-Goals

**Goals:**

- `gd` on a planning date in Neovim opens that day's journal, or a new buffer at the path Logseq would create.

**Non-Goals:**

- Go to definition on the time or the repeater as something other than the date: the whole `<…>` leads to the day.
- Find references from a journal to the tasks scheduled on its day.
- A date in block text that does not follow `SCHEDULED: ` or `DEADLINE: ` at the start of a line.

## Decisions

### One scan of planning lines

The weekday warning already reads planning dates: the `<…>` after `SCHEDULED: ` or `DEADLINE: ` at the start of a line that is not a bullet, outside a fenced code block, with a fence that may open after a bullet's `- `. The scan moves into `planning_dates`, and both the warning and the new lookup read from it, so the two cannot disagree on which lines hold a planning date.

### The whole date leads to the day

The range runs from `<` through `>`, and an offset just after `>` counts, as it does for a link. A cursor on the time or the repeater still means the day the task is on. The keyword `SCHEDULED:` leads nowhere, so a cursor at the start of the line keeps its ordinary meaning.

### Links first

The server asks for an occurrence at the position first and reads a planning date only when there is none. A planning line holds no link, so the order changes no answer today; it keeps the existing behavior first if the parser ever keeps something there.

### Read on request

The lookup scans the document's text for each request rather than keeping planning dates in the index. A page holds few planning lines, the scan reads each line once, and keeping them would grow every document of the index for a request that is rare.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a copy of the LSP fixture garden with `journals/2026_12_04.md` and a page holding `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>` and `  DEADLINE: <2026-12-09 Wed>`, `vim.lsp.buf.definition()` with the cursor in the first date opened `2026_12_04.md` at line 1 in 24 ms, and in the second opened a new buffer for `2026_12_09.md` in 13 ms. No `2026_12_09.md` existed on disk afterwards. A request with the cursor on `SCHEDULED` answered null. The dotfiles need no change.

On the encode garden, with the project page open and a planning line added at its end, 50 definition requests on the date took 0.05 ms at the median and 0.07 ms at the 95th percentile.

## Risks / Trade-offs

- [The scan reads the whole document for each request] → 0.07 ms at the 95th percentile on a 64 KB page; far under the 100 ms target.
- [A date that does not read as `yyyy-MM-dd` leads nowhere] → Logseq writes that form; another form is text Logseq does not schedule.

## Resolved Questions

### 1 - Does a click in Logseq open the journal?

No. Logseq 0.10.15 opens a date picker on the click. The answer here is Neovim navigation that Logseq offers by other means, such as its calendar.

### 2 - Should the server create the journal file?

No. As for a link to a journal without a file, the answer names the path, and Neovim opens a buffer that becomes the file when saved.

## Open Questions

None.
