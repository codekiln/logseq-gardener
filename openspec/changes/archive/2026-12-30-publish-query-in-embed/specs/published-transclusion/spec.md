## ADDED Requirements

### Requirement: Show a query box inside an embed

The publisher SHALL render a `{{query}}` macro or a `#+BEGIN_QUERY` block inside a block embed or a page embed as the query box it renders on the block's own page, with no diagnostic. The query SHALL run as its own block on the embedded page, so the block's properties, such as `query-table:: true`, apply, and the results match those on that page. Every page that embeds the query SHALL show the same box, numbered as on the embedded page, and the build SHALL report the query's diagnostics once. A query in an embed that query results show SHALL render the way query results render any query, which the `published-queries` requirement "List block results grouped by page" defines.

Logseq 0.10.15 draws the box in an embed: `macro-cp` in [`src/main/frontend/components/block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1475) calls `macro-query-cp` with no check for `:embed?`, and `block-embed` and `page-embed` render the embedded blocks with their own `:block`, which `custom-query` in [`src/main/frontend/components/query.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/query.cljs#L150) takes as the query's block.

This requirement decides how an embedded block renders, not which pages `lsg` knows, so the page cases of the Logseq parity rule do not apply.

#### Scenario: Query in a page embed
- **WHEN** page `A` holds `{{query (task TODO)}}` and a `TODO` block, and page `B` holds `{{embed [[A]]}}`
- **THEN** `B` shows `A`'s query box with the `TODO` block in its results, and the build reports no `Unsupported` diagnostic

#### Scenario: Query in a block embed keeps its block's properties
- **WHEN** a block on page `A` with `query-table:: true` holds `{{query (task TODO)}}`, and page `B` embeds its parent block with `{{embed ((uuid))}}`
- **THEN** `B` shows the query's results as a table

#### Scenario: Advanced query in a page embed
- **WHEN** page `A` holds a `#+BEGIN_QUERY` block titled `Open tasks`, and page `B` embeds `A`
- **THEN** `B` shows a query box titled `Open tasks`

#### Scenario: Query after an embed in the same block
- **WHEN** a block on page `C` with `query-table:: true` holds `{{embed [[A]]}} {{query (task TODO)}}`
- **THEN** `C`'s own query shows its results as a table
