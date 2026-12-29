## Why

`lsg preview` lays out the graph view again after every change to the garden and every time it starts. On a copy of logseq-encode-garden the layout takes about eleven seconds, so a person who opens the graph view after editing a page, or in a new Neovim session, waits that long even when no page or link changed. Since [PR #1581 · answer other pages while the graph is laid out](https://github.com/codekiln/logseq-gardener/pull/1581), other pages answer meanwhile, but the graph view itself still waits. Keeping the layout between preparations is the open point of [Issue #1567 · Preview: lay out the graph view without holding other pages](https://github.com/codekiln/logseq-gardener/issues/1567), the last gap with a plan on the Links and Pages page of the Logseq Desktop in Neovim audit.

## What Changes

- `lsg preview` keeps each graph layout it computes in a cache folder in the user's cache directory, `lsg/graph-layout` under `$XDG_CACHE_HOME`, `~/.cache` or, on Windows, `%LOCALAPPDATA%`, and reuses it when the garden's pages, links and forces are unchanged, across preparations and across runs.
- The cache folder keeps only the most recently used layouts, so it stays small.
- The preview still writes nothing inside the garden. Its promise to write no file now excepts the layout cache.
- `lsg publish` behaves as before.

## Capabilities

### New Capabilities

### Modified Capabilities

- `live-page-preview`: "Serve a garden's pages as publishing renders them" no longer says the preview writes no file at all; a new requirement, "Keep the graph view's layout between preparations", says where the layout is kept and when it is reused.

## Impact

- `src/preview.rs`: finds the user's cache folder and passes it as `SiteOptions::layout_cache`.
- `crates/logseq-gardener-sdk/src/site/graph_layout.rs`: `cached_layout` marks a reused file as recently used and removes the oldest layout files beyond a limit.
- `crates/logseq-gardener-sdk/src/site/mod.rs`: the `layout_cache` documentation states the limit.
- `tests/preview.rs`: the preview's tests point the cache at a folder inside each test's fixture.
