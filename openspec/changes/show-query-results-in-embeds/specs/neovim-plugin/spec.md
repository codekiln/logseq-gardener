## ADDED Requirements

### Requirement: Show a query's results inside an embed

An embed SHALL show the results of each `{{query …}}` macro and `#+BEGIN_QUERY` block in the embedded block or page under the query's last line, run as the query's own block on the embedded page, as Logseq 0.10.15 draws them. In [`block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1475) `macro-cp` calls `macro-query-cp` with no check for `:embed?`, and `block-embed` and `page-embed` render the embedded blocks with their own `:block`, which [`custom-query`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L150) takes as the query's block. The results SHALL show the lines the query shows on its own page, and SHALL follow the switch that shows query results.

The page cases of the Logseq parity rule do not apply: this requirement decides which block a query runs as, and the pages a query matches follow the query requirements in `garden-queries` and `garden-advanced-queries`.

#### Scenario: A page embed shows its query's results

- **WHEN** `pages/A.md` holds `- {{query (task TODO)}}` and `- TODO write`, and `pages/B.md` holds `- {{embed [[A]]}}`
- **THEN** the embed on `B` shows the query's line, then `Live query · 1 result` and `TODO write` under it, then `A`'s `TODO write` block

#### Scenario: The query runs as its block on the embedded page

- **WHEN** a `#+BEGIN_QUERY` with `:inputs [:parent-block]` that lists its parent's children sits under `Parent` on page `A`, and page `B` embeds `A` and, under a block of its own, embeds `Parent` by its id
- **THEN** both embeds show the query's results as the children of `A`'s `Parent`, not of a block on `B`

#### Scenario: The query switch hides the results

- **WHEN** the switch that shows query results is off
- **THEN** an embed shows each embedded query's lines as the page writes them, with no results
