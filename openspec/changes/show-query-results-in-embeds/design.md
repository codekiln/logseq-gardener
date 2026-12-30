## Context

Logseq 0.10.15 draws a query inside an embed like any other query. `macro-cp` in [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1475) calls `macro-query-cp` with no check for `:embed?`. `block-embed` and `page-embed` in the same file render the embedded blocks with their own `:block`, and [`custom-query`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L150) takes that block as the query's block. So an input such as `:parent-block`, and a property such as `query-table:: true`, come from the embedded page.

Before this change, `lsg/embeds` copied each embedded line as the page writes it, and `lsg/queries` laid out results only for queries the buffer itself holds. [PR #2036](https://github.com/codekiln/logseq-gardener/pull/2036) makes the published site run a query in an embed as its block on the embedded page.

## Goals / Non-Goals

**Goals:**

- An embed in Neovim shows each embedded query's results under the query's last line, laid out as `lsg/queries` lays them out on the query's own page.
- The query runs as its own block on the embedded page, as Logseq and the published site run it.

**Non-Goals:**

- Picking a result of an embedded query with `<CR>`, or changing its table with the `<localleader>q` keys, as you can on the query's own page.

## Decisions

- **`lsg/embeds` carries the results.** The server runs the embedded page's queries with the same `query_views` that answers `lsg/queries` for that page, and puts each query's lines after the embed line that holds the query's end. The plugin already draws an embed as one set of virtual lines, so results inside it need no second request and stay in order with the embed's own lines. A separate request would make the client interleave two answers by line.
- **Each line keeps its query kind.** A result line has the kind `query` and a `query` field with the kind `lsg/queries` uses, such as `title` or `row`, so the plugin reuses the query highlight groups.
- **Queries run once per embedded page in a request.** The views are cached by page for one `lsg/embeds` answer, so a page embedded twice runs its queries once.
- **Fetching embeds with results waits while you type.** The server compares embeds after each change to decide whether to ask for new inlay hints, and that comparison uses the embeds without results, so it runs no query. When the plugin fetches embeds that show results, after the server asks or after a change to another page, it waits until you leave Insert mode, as `lsg.query` does for a page's own queries. Coming back to a buffer fetches them again.
- **The query switch covers them.** With `<leader>uQ` off, an embed shows no results, as a page shows none for its own queries, and the plugin asks `lsg/embeds` with `queries: false`, so the server runs no embedded query.

## Risks / Trade-offs

- [A page that embeds pages with many queries makes each `lsg/embeds` request run them] → Queries run once per embedded page in a request, and the plugin waits while you type before it fetches embeds that show results.
- [A block embed runs every query on the embedded block's page, not only those in the block] → Running a page's queries reuses the layout `lsg/queries` gives that page. If a block embed of a page full of queries proves slow, the layout can run only the queries in the lines the embed shows.
