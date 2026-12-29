## Context

[Issue #1434](https://github.com/codekiln/logseq-gardener/issues/1434) added a namespace search: `lsg.namespaceFiles` turns a namespace into the files of its pages, and the plugin opens the snacks.nvim grep picker on those files, from `:Lsg search <name>` or `\/` with a count for levels up. On a journal, `\/` says the page has no namespace to search.

A journal's file name follows the garden's `:journal/file-name-format`, such as `2026_12_28.md` by default, and the index already reads each journal's date from it. A search limited by a file glob needs the reader to know that format; a search limited by the date does not.

Logseq 0.10.15 has no search by date: its search box's filters are commands, pages, whiteboards, blocks, files, recents and the current page ([`cmdk.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/cmdk.cljs)). Its journals view lists every journal, newest first, with no way to choose dates.

Ways to name a range that were weighed:

- **ISO dates with `..`**, such as `2026-12` or `2026-11-15..2026-12-15`. Short, sortable, the same in every garden whatever its title format, and the form `:Lsg journal 2026-12-28` already takes.
- **The garden's journal title format**, such as `Dec 28th, 2026`. It matches what a reader sees, but has no way to name a month and is long to type.
- **Relative words**, such as `last 30 days`. Useful, but they add a small language to learn; a count on `\/` from today's journal covers the common case of "this month" and "this year".

## Goals / Non-Goals

**Goals:**

- Search one month, one year or any span of journals by typing the dates, in any garden.
- From a journal, search its month or year with the key already used to search a namespace.

**Non-Goals:**

- Completing dates on the command line, such as the months that have journals. The text is short and the reader knows the month they want.

## Decisions

### A server command, `lsg.journalFiles`

The server knows every journal's date, so it answers with the files, as `lsg.namespaceFiles` does for a namespace, and any editor can use it. The argument is `{ "range": "2026-12" }`, or `{ "textDocument": …, "up": n }` from a journal. The answer has the same shape as `lsg.namespaceFiles`: a `name` for the picker's title and `files`, newest first, so the plugin reuses its grep code.

### The range: ISO dates, a year, a month or a day, and `..` between two of them

`2026` is the year, `2026-12` the month and `2026-12-28` the day. `A..B` runs from the first day of `A` through the last day of `B`, so `2026-11..2026-12` is November and December. The range is read in Rust in the SDK, next to the journal date code, so every client reads it the same way. An end before the start, or text that is not a range, gets null.

Alternative considered: the garden's title format, which cannot name a month.

### `:Lsg search` takes a range as well as a namespace

When the text after `:Lsg search` is a range, the plugin searches journals, and otherwise a namespace. One command to remember is easier than two. A page whose name is a range, such as a page titled `2026`, is then reached as a namespace only by `\/` from its own page; such pages are rare, and journals already name the years.

Alternative considered: a separate `:Lsg journals` command, which is one more name to learn for the same action.

### `\/` on a journal goes up from month to year to every journal

A count on `\/` already means "this many levels up" in a namespace, so on a journal it does the same along the calendar: `\/` searches the journal's month, `1\/` its year, and `2\/` or more every journal. The day alone is the page itself, which Vim's `/` searches already. The plugin asks `lsg.namespaceFiles` first, and asks `lsg.journalFiles` when that answers null, so a page is never taken for a journal.

## Risks / Trade-offs

- [A page titled like a range, such as `2026`, can no longer be named after `:Lsg search`] → `\/` on the page still searches its namespace. Such titles are rare because journals already name the dates.
- [Many journals on Windows] → Every journal of a large garden may not fit on `rg`'s command line on Windows; the plugin then searches with `vimgrep` into the quickfix list, as it does for a large namespace.

## Open Questions

None.
