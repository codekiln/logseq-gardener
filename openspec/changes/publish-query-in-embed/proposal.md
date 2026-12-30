## Why

A `{{query}}` or `#+BEGIN_QUERY` block inside `{{embed ((uuid))}}` or `{{embed [[page]]}}` publishes as literal text, and `lsg publish` reports `Unsupported macro (including embeds and queries); preserved as literal text`. Logseq 0.10.15 shows the query box there, so a reader of the published page misses results that Logseq shows. See [Issue #2016 · Publish: a query in an embedded block or page is kept as literal text with a diagnostic](https://github.com/codekiln/logseq-gardener/issues/2016).

## What Changes

- A query inside a block embed or a page embed publishes as a query box, with no diagnostic.
- The embedded query runs as its own block on the embedded page, so that block's properties, such as `query-table:: true`, apply wherever the block is embedded.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `published-transclusion`: embeds show the query boxes of the blocks they embed.

## Impact

- `crates/logseq-gardener-sdk/src/site/render.rs`: the renderer runs queries inside embeds, as the embedded page's block.
- `crates/logseq-gardener-sdk/src/site/queries.rs`: each query box renders once, and every page that embeds it shows the same box.
- A page that embeds a query now links the query script and styles, and the one-page preview sends the page to a full rebuild, as it does for a page with its own query. Neither needs a code change.
