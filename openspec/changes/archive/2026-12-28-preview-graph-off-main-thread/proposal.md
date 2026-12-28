## Why

`lsg preview` answers every request on one thread. The first request for the graph view's layout, `_graph/default.bin`, waits for the layout, and on a garden of about 11,500 pages that takes about ten seconds. Until it finishes, every other page in the browser waits too, so opening the graph view freezes the preview. [Issue #1567 · Preview: lay out the graph view without holding other pages](https://github.com/codekiln/logseq-gardener/issues/1567) measured it and is the gap the Links and Pages page of the Logseq Desktop in Neovim audit lists.

## What Changes

- A request for the graph's layout or for a page's graph data waits on its own connection while the layout runs, and the preview answers every other request meanwhile.
- A second request for the same graph file while the layout runs waits for the same work; nothing is laid out twice in one preparation.
- Keeping the layout between preparations, the issue's second point, stays out of this change. It needs a decision on where the preview may write a cache, and gets its own change.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-page-preview`: the requirement "Render a page once, when it is asked for" adds that a graph file still being computed holds only the request that asked for it.

## Impact

- `crates/logseq-gardener-sdk/src/site/graph.rs`: `Pending` hands out its results to any thread that waits, in place of one `join`.
- `crates/logseq-gardener-sdk/src/site/mod.rs`: `PreviewSite::get` can answer "ready later" with a handle the caller waits on.
- `src/preview.rs`: the main loop sends that handle back to the connection thread, which waits on it.
- `lsg publish` keeps joining the graph threads as it does today.
