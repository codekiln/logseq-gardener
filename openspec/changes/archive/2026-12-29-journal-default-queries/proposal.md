## Why

Logseq Desktop shows, below today's journal, every query a graph lists under `:default-queries {:journals [...]}` in `logseq/config.edn`. A new graph gets NOW and NEXT, and a person can change them, remove them or add their own. In LazyVim, `\jn` lists Logseq's shipped NOW and NEXT whatever the graph's config says, so a graph with its own queries sees lists that Logseq doesn't show it. [Issue #1740 · List the queries a graph's :default-queries defines for today's journal, not only the built-in NOW and NEXT](https://github.com/codekiln/logseq-gardener/issues/1740) asks for the graph's own queries.

## What Changes

- The garden index reads `:default-queries {:journals [...]}` and answers, for each query in order, with its title and its results for a day: the blocks or pages it matches, or the reason `lsg` can't run it yet.
- Logseq's shipped NOW and NEXT maps run as `lsg` runs them today. A simple query, written as a string or a list, runs with the evaluator `lsg` uses for `{{query}}`. A Datalog query over pages runs with the Datalog subset the language server already runs. Any other Datalog query is reported as not yet supported, by title.
- A graph without `logseq/config.edn` gets the two shipped queries, which Logseq writes into the file when it opens the graph. A config without `:default-queries` gets none, as in Logseq.
- `lsg.nowAndNext` answers with the results of every query, each item's text starting with the query's title as the config writes it. A query `lsg` can't run gives one item, without a place, that says so.
- `\jn` and `:Lsg now` keep their names and show the items in a quickfix list titled `Today's queries`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the NOW and NEXT lists become the results of the graph's journal default queries.
- `language-server`: `lsg.nowAndNext` answers with the results of each default query, titled as the config titles it.
- `neovim-plugin`: `:Lsg now` and `\jn` show those results, under a quickfix title and empty message that fit any query.

## Impact

- A new `crates/logseq-gardener-sdk/src/index/journal_queries.rs` runs the queries; `now_next.rs` recognises the shipped maps; `garden_settings.rs` keeps the queries' text.
- `crates/logseq-gardener-lsp/src/features/commands.rs`, `lua/lsg/commands.lua` and `lua/lsg/keys.lua` change the command, the quickfix title and the message.
- The Tasks and Journals audit pages, the `\jn` keymap page, the Neovim Cheat Sheet, `doc/lsg.txt` and book lesson 08 say what `\jn` lists and which query forms aren't supported yet.
