## Context

`GardenIndex::subject_at` picks what find references lists: the page, block or property key of the occurrence at the cursor, and the document's own page anywhere else. A planning date such as `<2026-12-04 Fri>` after `SCHEDULED: ` holds no occurrence, so `gr` there lists the references of the page the task is on. Go to definition already reads the planning date at an offset with `planning_date_at` in `planning_dates.rs` ([PR #789](https://github.com/codekiln/logseq-gardener/pull/789)), and the references of a journal already include the planning dates of its day ([PR #794](https://github.com/codekiln/logseq-gardener/pull/794)).

## Goals / Non-Goals

**Goals:**

- `gr` on a planning date lists what `gr` in that day's journal lists.

**Non-Goals:**

- Hover on a planning date.
- Find references on a date written in a block's text, such as `- Note SCHEDULED: <2026-12-04 Fri>`, which Logseq does not schedule.

## Decisions

### The day's journal as the subject

At an offset inside no occurrence, `subject_at` asks `planning_date_at` for a planning date there. When one is found, the subject is `page_id` of the journal title of its date: the journal's document when it has a file, and the journal date otherwise. `references` then gives the same list as on a link to that journal, so the two cannot drift apart. The offset counts from `<` through `>` and just after `>`, as it does for go to definition.

### The date under the cursor stays in the list

The list includes the planning date under the cursor, as a link's references include that link. Neovim then shows the task in the quickfix list with the day's other tasks and links.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a copy of the LSP fixture garden with `journals/2026_12_04.md`, a page holding `[[Dec 4th, 2026]]`, and a page holding `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>`, `  DEADLINE: <2026-12-09 Wed>` and `[[Dec 9th, 2026]]`:

- `vim.lsp.buf.references()` on the first date filled the quickfix list with the journal's first line, the `[[Dec 4th, 2026]]` link and the `SCHEDULED:` line.
- A references request on `<2026-12-09 Wed>` answered with that date and the `[[Dec 9th, 2026]]` link, and one on `DEADLINE` answered with the start of the page itself, the declaration the request asked for.

The dotfiles need no change.

On the encode garden, with an unsaved buffer holding `  SCHEDULED: <2026-12-03 Thu>`, 50 references requests on the date took 15 ms at the median and 15 ms at the 95th percentile, most of it reading the planning dates of every document.

## Risks / Trade-offs

- [`gr` on a planning date no longer lists the page's own references] → `gr` elsewhere in the block, such as on the task's first line, still lists them.

## Resolved Questions

### 1 - Should the cursor's own planning date be left out?

No. Find references on a link includes that link, and Neovim's `vim.lsp.buf.references()` lists every location it receives.

## Open Questions

None.
