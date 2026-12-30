## Why

When a Neovim user opens a page that embeds another page, the embed shows a query in the embedded page as its source line, such as `{{query (task TODO)}}`, with no results. Logseq 0.10.15 shows the query's results there, run as the query's own block on the embedded page, so the reader sees in Neovim less than Logseq shows on the same page. [Issue #2035](https://github.com/codekiln/logseq-gardener/issues/2035) reports the gap, found while the published site got the same fix in [PR #2036](https://github.com/codekiln/logseq-gardener/pull/2036). Running the query as the block on the embedded page, as the published site does, keeps Neovim and the site in agreement. The design's Context gives the Logseq source.

## What Changes

- `lsg/embeds` runs each query in an embedded block as its own block on the embedded page and adds the query's result lines under the query's last line, with the kinds `lsg/queries` gives them.
- The plugin draws those lines in the query colours, hides them when the query switch is off, and fetches the embeds again when another page changes, waiting while you type.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: an embed shows the results of a query in the embedded block or page.

## Impact

- `crates/logseq-gardener-sdk/src/index/embeds.rs`: the embed layout takes an optional query runner.
- `crates/logseq-gardener-lsp/src/features/embeds.rs` and `queries.rs`: `lsg/embeds` runs the queries and names each result line's kind.
- `lua/lsg/embed.lua` and `lua/lsg/query.lua`: drawing, the switch and refreshing.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
