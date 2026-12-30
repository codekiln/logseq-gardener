## Why

Logseq 0.10.15's guide to advanced queries lists page names with `:find ?name`, counts a page's blocks with `:find (count ?b)`, and lists the children of the query's own block with `[?b :block/parent ?current-block]` and the `:current-block` input ([Advanced Queries](https://github.com/logseq/docs/blob/master/pages/Advanced%20Queries.md), examples 5, 6, 18 and 19). In LazyVim, `gr` in such a `#+BEGIN_QUERY` block and `\jn` for such a default query show a warning that names the form. [Issue #1887](https://github.com/codekiln/logseq-gardener/issues/1887) lists these as what remains in the Queries area after [PR #1886](https://github.com/codekiln/logseq-gardener/pull/1886).

## What Changes

- A Datalog `:find` can name variables and the aggregates `count`, `count-distinct`, `sum`, `avg`, `min` and `max`, as well as `(pull ?x [*])`. The result is a list of values, as Logseq shows it: each value of each result on its own line.
- When a `:result-transform` returns values that are neither pages nor blocks, such as `(map :block/content result)`, the editor shows the values, as Logseq does, instead of dropping them.
- A query can read a block's `:block/parent`: its parent block, or its page for a top-level block. A pulled block holds `:block/parent`.
- The inputs `:current-block` and `:parent-block` resolve to the query's own block and that block's parent. A default query has no block, so they stay keywords there, as in Logseq.
- The query view under a query block lists the values, `gr` shows them in a message, and `\jn` lists them as quickfix lines without a location.
- The Neovim plugin shows every message `lsg lsp` sends. In LazyVim, noice.nvim replaces Neovim's handler for these messages with one it never defines, so they were dropped.
- The published site runs value results over its pages when the map has a `:view`.
- `:block/created-at`, `:block/updated-at` and the millisecond inputs move to [Issue #1896](https://github.com/codekiln/logseq-gardener/issues/1896).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-advanced-queries`: the subset gains value and aggregate `:find` shapes, `:block/parent`, and the `:current-block` and `:parent-block` inputs; a transform's values are shown.
- `garden-queries`: the example of a form outside the subset becomes `:block/created-at`.
- `garden-index`: a default query can find values, and the example of a query `lsg` can't run becomes `:block/created-at`.
- `language-server`: `gr` and `lsg.nowAndNext` show values, and their examples of a query they can't run use `:block/created-at`.
- `neovim-plugin`: the plugin shows the server's messages itself, since LazyVim's noice.nvim drops them.

## Impact

- `crates/logseq-gardener-sdk/src/query_datalog.rs`: the `:find` shapes, aggregates, `:block/parent` and the two inputs.
- `crates/logseq-gardener-sdk/src/query_advanced.rs`: value results for the editor and the publisher.
- `crates/logseq-gardener-sdk/src/index/`: a `Values` match, shown in the query view, `\jn` and the query results command.
- `crates/logseq-gardener-lsp/src/features/references.rs`: `gr` shows values in a message.
- `lua/lsg/server.lua`: the client's own handler for the server's messages, checked in `mise run lsp:nvim-check`.
- Docs: the Queries audit rows and gap table, the compatibility page, the `\jn` key page, and today's journal.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/AI/Rule/Fix-the-Class-Not-the-Instance](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Fix-the-Class-Not-the-Instance.md)
