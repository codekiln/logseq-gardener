## Context

Logseq 0.10.15 rebuilds a planning date from its year, month and day: [`timestamp->text` in `handler/repeated.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/repeated.cljs#L39-L43) reads `year`, `month` and `day` from the parsed date and writes the weekday from them. The weekday in the text plays no part in when the task shows. A date typed or edited by hand, such as `<2026-12-04 Mon>`, therefore reads as Monday in the file and shows on Friday in the agenda.

`lsg lsp` already reports missing blocks, repeated ids, embeds of missing pages and links to missing asset files as diagnostics, and offers code actions of the kinds `refactor` and `refactor.extract`. Completion after `SCHEDULED: <` already writes the right weekday for a new date.

## Goals / Non-Goals

**Goals:**

- See in Neovim when a planning date's weekday names another day, and fix it from the code action menu.

**Non-Goals:**

- Check the time or the repeater after the weekday.
- Report a date that does not read as `yyyy-MM-dd`. Logseq writes that form, and another form is text Logseq does not schedule.

## Decisions

### A warning on the weekday

The task still shows on the date's day, so the text works; its author most likely meant one of the two days and wrote the other. That is the meaning of `Warning` in the index. The range is the weekday, the part the fix changes.

### The same lines as completion

A planning date is read where completion reads one: after `SCHEDULED: ` or `DEADLINE: ` at the start of a line that is not a bullet. A fenced code block is skipped, since its text is not a block's planning. A fence often opens on a bullet's first line, as `- ```, and closes on a line of its own, so the scan reads a fence after a bullet's `- ` too.

### Any letter case is the right day

`fri` names Friday as clearly as `Fri`. Warning on case alone would mark text that schedules correctly and reads correctly.

### A quick fix that needs no file creation

The fix edits one word of the open document. It is the kind `quickfix`, preferred, and offered also to an editor that creates no files, so the gate that keeps the page-creating actions from such an editor no longer stops every action. The server reads the fix from the document's problems, so the warning and the fix cannot disagree.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a copy of the LSP fixture garden with a page holding `- TODO Sow the beans` and `  SCHEDULED: <2026-12-04 Mon 10:00 .+1w>`, the buffer showed one warning on `Mon`, columns 25 to 28 of line 2: `2026-12-04 is a Fri, and the text says Mon`. A `textDocument/codeAction` request with the cursor on `Mon` answered `Write the weekday Fri`, of the kind `quickfix` and preferred, in 0.7 ms. Applying its edit left `  SCHEDULED: <2026-12-04 Fri 10:00 .+1w>`, and the warning went away. The dotfiles need no change.

On the encode garden, with the project page open and a wrong date added at its end, 50 requests for quick fixes took 0.05 ms at the median and 0.08 ms at the 95th percentile.

## Risks / Trade-offs

- [The server checks every planning line of a document each time it computes the document's problems] → The scan reads each line once; a page holds few planning lines.
- [A weekday in another language, such as `Fr`, gets a warning] → Logseq writes English weekday names with `EEE` in the default locale, and the fix writes that name.

## Resolved Questions

### 1 - Error or warning?

Warning. The task shows on the date's day, as Logseq reads it.

### 2 - Does a page need to be open for the warning?

No. The warning comes with the other problems, so a file changed on disk that holds a wrong weekday gets it too.

## Open Questions

None.
