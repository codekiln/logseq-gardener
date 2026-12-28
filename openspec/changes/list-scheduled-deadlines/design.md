## Context

Logseq 0.10.15 draws the list in [`scheduled_deadlines.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/scheduled_deadlines.cljs#L13-L35), on today's journal only, unless `:feature/disable-scheduled-and-deadline-query?` is `true`. The query in [`get-date-scheduled-or-deadlines`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/model.cljs#L1285-L1318) takes every block with a `:block/scheduled` or `:block/deadline` day `d` where:

- the block's marker is not `DONE`, `CANCELED` or `CANCELLED`; a block with no marker counts;
- `d` is no later than today plus [`:scheduled/future-days`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L526-L529), which is 7 unless the setting is an integer;
- `d` is today or later, or the block is repeated. The parser marks a block repeated when either of its dates has a repeater such as `.+1d` ([`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L254-L271)).

Logseq shows the blocks in outline order, grouped by page. `lsg`'s index already reads planning dates (`planning_dates.rs`) and a block's marker (`task_markers.rs`), and `gr` in a journal lists that day's dates through find references.

## Goals / Non-Goals

**Goals:**

- One key lists the blocks Logseq would show on today's journal, from any page.
- The server holds the rule, so every editor gets the same list.

**Non-Goals:**

- Drawing the list inside the journal buffer. Neovim has no place below a buffer's text; the quickfix list is where LazyVim shows a list of places, as [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md) asks for a references panel.
- The "NOW" and "NEXT" lists, which [Issue #1340](https://github.com/codekiln/logseq-gardener/issues/1340) tracks.

## Decisions

**A server command, `lsg.scheduledDeadlines`, that answers with places and text.** Each item has a `uri`, the `range` of the block's first line and a `text`: the first line after its bullet, then each planning date as written, such as `TODO Pay rent  DEADLINE: <2026-12-30 Wed>`. The client puts the items in a list without reading the files. Items come in path order and then source order, so each page's blocks stay together, as Logseq groups them. The command takes an optional `{"date": "yyyy-MM-dd"}` for the day to count from, which tests use; without it the day is the server's local date, the date Logseq calls today.

**`\js` and `:Lsg scheduled`.** `j` is the journal group, where `\jj` opens today's journal, and `s` is for "scheduled". The key works in any page, since the list is about today rather than the page in the buffer. `\js` is free in the plugin, in LazyVim and in its extras. `\s` alone opens a link in a split, so the list could not take it.

**The key lists even when `:feature/disable-scheduled-and-deadline-query?` is `true`.** The setting hides a section Logseq draws without being asked. A key runs only when the person asks for the list, so hiding the answer would only puzzle them. `lsg` does not read the setting.

**Today's journal needs no file.** The list counts from the date, not from a journal page, so it works before today's journal exists.

**Page cases from the parity rule.** The list is about blocks, not page names, so the cases for links, tags, property values, aliases, namespace parents, letter case and the built-in pages do not apply. A page hidden by `public:: false` still shows in Logseq's app, so it shows here; `lsg`'s index already leaves out the files `:hidden` names, as Logseq does. A journal with a file and a journal without one is covered by the decision above.

## Risks / Trade-offs

- [A quickfix list does not update as tasks change] → `\js` runs again in a moment, and the list is a snapshot, as `\u` for unlinked references is.
- [A `SCHEDULED:` line further down a block, after other text, counts here; Logseq's parser may read a planning line only right after the first line] → `lsg`'s `/Scheduled`, `gr` in a journal and hover already read planning lines this way, so the list agrees with them. Logseq's own picker always writes the line right after the first line, where both agree.
- [Logseq groups pages in no fixed order] → Path order is stable and keeps each page together, which is what a reader needs from the grouping.
