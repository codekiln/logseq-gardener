## Context

Logseq 0.10.15 draws each map under `:default-queries {:journals [...]}` below today's journal ([`page.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/page.cljs#L211-L226), called from [`journal.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L66)). The maps come only from the config: Logseq's `default-config` adds no queries ([`state.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/state.cljs#L335-L345)), and a new graph's config holds NOW and NEXT because Logseq copies its template ([`config.edn`](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L206-L241)). A query whose title is one of the default queries' titles and whose result is empty is not drawn ([`query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L188)).

[PR #1626 · list the NOW and NEXT tasks of today's journal with \jn](https://github.com/codekiln/logseq-gardener/pull/1626) built the shipped NOW and NEXT lists in Rust and lists them whatever the config holds, because `lsg` can't run their Datalog over blocks. `lsg` already has what the other query forms need: `query::default_journal_queries` reads the maps' text for the publisher, and `GardenIndex::query_matches` runs a `{{query}}` macro or a `#+BEGIN_QUERY` block, simple or Datalog over pages, for the language server.

## Goals / Non-Goals

**Goals:**

- `\jn` lists what Logseq shows below today's journal for the graph at hand: its own queries, in its order, with its titles.
- The shipped NOW and NEXT, which every garden codekiln keeps still holds, keep working.
- A query `lsg` can't run says so by title, in the list, instead of disappearing.

**Non-Goals:**

- A Datalog engine over blocks. Only the template's NOW and NEXT run, by recognising their text.
- `:view` functions and `:result-transform` outside the template's NOW. The quickfix list shows rows, not a view.
- The global config in `~/.logseq/config.edn`, which Logseq merges in. `lsg` reads no global config anywhere.
- Rendering the shipped NOW and NEXT on the published site, which skips Datalog default queries today.

## Decisions

**Recognise the template's maps by their text, ignoring whitespace.** The `:query`, `:inputs` and `:result-transform` of NOW and of NEXT are compared with the template's after collapsing whitespace. A graph that edits NOW's markers or day range no longer matches and is reported as unsupported, which is honest: `lsg` would otherwise list tasks Logseq doesn't. Matching on the title instead would list the shipped tasks for a changed query.

**A garden without `logseq/config.edn` gets the template's queries.** Logseq writes the template into a graph it opens, so the graph a person sees in Logseq has NOW and NEXT. A config that exists without the key gets none, as Logseq draws none.

**Keep `\jn`, `:Lsg now` and `lsg.nowAndNext`.** Every new graph's default queries are NOW and NEXT, the mnemonic book lesson 08 teaches, so the key still names what most readers see. Renaming the key to `\jq` would make the lesson, the cheat sheet and the keymap page change for no change in what those readers see. The quickfix title and the empty message change, because they would be wrong for a graph with other queries; the which-key description names both: `Today's queries (NOW, NEXT)`.

**Titles as the config writes them, emoji included.** The item text starts with `🔨 NOW: ` for the template, as Logseq titles the box. PR #1626 stripped the emoji from a fixed name; with any title possible, keeping the config's text is the rule a reader can predict.

**One item, without a place, for a query `lsg` can't run.** The quickfix list holds text-only items, so the reason shows in the list where the query's results would be, and `<CR>` on it does nothing. A notification would vanish, and leaving the query out would hide the gap.

**Run simple and page queries through `query_matches`' code.** The evaluator gains a way to run a query that belongs to no block, so no own block is left out. The results are the same as a `{{query}}` with the same text on a page, so `\jn` and a `{{query}}`'s references agree.

**Leave out empty queries.** Logseq draws nothing for a default query with no results, and a quickfix list has no place for an empty heading.

## Risks / Trade-offs

- [A config that reformats NOW with a comment inside the map no longer matches] → Comments are rare inside the query; the item names the query as unsupported, so the reader sees why.
- [A query with no `:title`] → Logseq shows no title; the item uses the simple query's text, or `Query` for Datalog, so the reader can still tell the items apart.
- [The quickfix list doesn't update as tasks change] → `\jn` runs again in a moment, as before.
