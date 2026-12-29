## Context

Logseq's Page graph panel draws a page, the pages it links to and the pages that link to it ([`build-page-graph`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/handler/graph.cljs)). The publisher already computes the same neighbourhood with `GraphIndex::neighbourhood` in `crates/logseq-gardener-sdk/src/graph.rs`, and `lsg preview` serves it to the published site's Page graph card. The language server has no page graph: it keeps a `ReferenceIndex` for queries, built with a resolver that also answers names without a file, which `GraphIndex` can't read.

## Goals / Non-Goals

**Goals:**

- List the pages of a page's page graph in Neovim, with the direction of each link, so a reader can move to a neighbour.
- Match the pages Logseq's panel draws, including its journals switch.

**Non-Goals:**

- Drawing the graph in a terminal. `\v` previews the page in a browser, where the right sidebar's Page graph button draws it.
- The edges among the neighbours, which a list can't show.

## Decisions

### A picker of pages, not a split or the quickfix list

`logseq-to-lazyvim.md` maps a sidebar panel to a split or the quickfix list. The panel's content is a set of pages, not places in files, so the quickfix list would point at line 1 of each file, and a split would need its own buffer format. A `vim.ui.select` picker, as `\h` uses for the hierarchy, lists pages by name and opens the one picked, and LazyVim shows it in snacks.nvim. The arrows `→`, `←` and `↔` show the direction the panel's edges show.

### `\g` for graph, `\G` with journals

`g` stands for graph, as Logseq's `g g` opens the graph view, and is free under the local leader. Shift adds the journals, the larger graph. The command is `:Lsg graph`, with `journals` as its argument.

### Reuse `GraphIndex` in the server

`GraphIndex` already follows Logseq's rules and is tested against the published Page graph. The server builds it from a second `ReferenceIndex` whose resolver answers only pages with a file, as the publisher's does, so names without a file become reference-only nodes. `QueryIndex` keeps this index between requests and updates it from the same list of changed documents as the query index. A new `GraphIndex::page_links` answers the neighbourhood's pages with the direction of each link, which `neighbourhood` drops when it makes edges undirected.

Building `GraphIndex` on each request reads every page's relations once. On codekiln's garden that is well under the time a picker takes to open; caching it can come later if a larger garden needs it.

## Risks / Trade-offs

- [The page graph of a page that hundreds of journals name is long] → the picker filters as the reader types, and without `journals` the list leaves those journals out, as Logseq does.
- [A second reference index uses memory] → it is built only when a reader first asks for a page graph.
