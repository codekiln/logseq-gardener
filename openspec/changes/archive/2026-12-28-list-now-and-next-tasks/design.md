## Context

Logseq 0.10.15 draws the queries under `:default-queries {:journals [...]}` below today's journal, and not in the sidebar ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L211-L226)). The `logseq/config.edn` that Logseq writes into a new graph holds two ([`config.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L206-L241)):

- **🔨 NOW**: blocks whose `:block/marker` is `NOW` or `DOING`, on a journal whose day is from `:14d` through `:today`, sorted by `:block/priority` with `"Z"` for none.
- **📅 NEXT**: blocks whose marker is `NOW`, `LATER` or `TODO`, on a journal whose day is after `:today` and before `:7d-after`.

`:14d` resolves to the day 14 days before today and `:7d-after` to the day 7 days after ([`db.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/util/db.cljs#L25-L29)). Logseq shows a query's blocks without a block whose parent is also in the result, since the parent shows it nested ([`result.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query/result.cljs#L58-L74)).

`lsg` reports Datalog queries over blocks as unsupported, so it can't run these as written. [PR #1612 · list the tasks scheduled or due in the coming days with \\js](https://github.com/codekiln/logseq-gardener/pull/1612) built the neighbouring "SCHEDULED AND DEADLINE" list as a server command, `lsg.scheduledDeadlines`, and the key `\js`; this change follows its shape.

## Goals / Non-Goals

**Goals:**

- One key lists what Logseq shows as NOW and NEXT below today's journal, from any page.
- The server holds the rule, so every editor gets the same lists.

**Non-Goals:**

- Running Datalog queries. The two lists are built in Rust from what they ask for.
- Running a graph's own changed or added `:default-queries`.
- Drawing the lists inside the journal buffer, for the reason PR #1612 gives: Neovim has no place below a buffer's text, and the quickfix list is where LazyVim shows a list of places.

## Decisions

**Build the two shipped queries in the index, not a Datalog engine.** The queries ask for a marker and a journal day, which the index already reads (`task_markers.rs`, `journal_date_of`). A query engine is a far larger change and is not needed for the two lists Logseq writes into every new graph.

**List both, whatever `:default-queries` holds.** A graph that removed or changed the queries shows something else in Logseq; reading the EDN query to decide would mean matching Datalog text. A key runs only when a person asks for these lists, as PR #1612 reasons for `:feature/disable-scheduled-and-deadline-query?`, so the key always gives the shipped lists.

**One command and one quickfix list, NOW first.** Logseq shows both lists together, one above the other. Each item's text starts with `NOW:` or `NEXT:` so the reader sees which list a task is in. The two day ranges do not overlap, so a block is in one list at most.

**`lsg.nowAndNext`, `:Lsg now` and `\jn`.** `j` is the journal group, beside `\jj` for today and `\js` for the scheduled list; `n` is for NOW and NEXT, the two lists' names. `\jt` is tomorrow's journal already, so "tasks" can't take `t`. `:Lsg tasks` would sit too close to `:Lsg task`, which moves a block to its next state, so the subcommand is `now`. `\jn` is free in the plugin, in LazyVim and in its extras.

**Order.** Blocks come in path order, then source order. With Logseq's default `yyyy_MM_dd` journal file names that is the order of the days. NOW is then sorted by priority with a stable sort, as Logseq's `sort-by` is stable. Logseq takes the order before the sort from Datascript's result set, which has no fixed order, so path order gives the same blocks in an order that stays the same from one run to the next.

**Page cases from the parity rule.** The lists are about blocks on journals, not page names, so the cases for links, tags, property values, aliases, namespace parents, letter case and the built-in pages do not apply. A journal without a file holds no blocks, so it adds nothing. A journal hidden by `public:: false` still shows in Logseq's app, so its tasks are listed; `lsg`'s index already leaves out the files `:hidden` names, as Logseq does.

## Risks / Trade-offs

- [A graph with its own `:default-queries` sees different lists in Logseq] → The lists are the ones Logseq ships; the audit row says so.
- [A page in `pages/` whose title is a date counts as a journal in Logseq but not here] → Logseq writes journals into `journals/`, so such a page is rare.
- [A quickfix list does not update as tasks change] → `\jn` runs again in a moment, as `\js` and `\u` do.
