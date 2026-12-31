## ADDED Requirements

### Requirement: Redraw query results as the person types

On a page that shows a query of its own, and on today's journal in a garden with default journal queries, the live view SHALL redraw the page after each change with the query results the new text gives, as Logseq 0.10.15 re-runs a query when the blocks it reads change ([`query_react.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/db/query_react.cljs#L92)). The view SHALL show no notice that the change waits for a save, unless the page shows another page's query box, as the `Queries` reason of `render_text` says.

#### Scenario: A task typed on today's journal

- **WHEN** the garden has a default journal query `(task TODO DOING)`, today's journal is open in Neovim and in the browser, and the person types `- DOING write the journal`
- **THEN** the browser shows the block and the default query's new count before the person saves

#### Scenario: A query on the page

- **WHEN** a page holds `{{query (task TODO)}}` and the person types a new `TODO` block on that page
- **THEN** the browser shows the query's results with the new block before the person saves
