## Why

Logseq 0.10.15 draws each property key as a link to the page of the same name, so a click on `serves` in `serves:: 8` opens the page `serves`. In Neovim, `gd` and `K` on a property key do nothing, and the only way to reach the key's page is to type its name. [Issue #910 — Open the page of a property key with gd and K in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/910) scopes this change.

## What Changes

- `textDocument/definition` on a property key returns the location of the key's page, as it does for a link to that page: its file, or the file Logseq would create for it.
- `textDocument/hover` on a property key shows the summary of the key's page, as a link to that page does.
- A garden that sets `:property-pages/enabled?` to anything other than `true` or `nil` keeps today's answers: an empty list for definition and null for hover.
- `lsg/How To/Edit a Garden in Neovim` and the `lsg lsp` help text mention property keys.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: go to definition and hover on a property key.

## Impact

- `crates/logseq-gardener-sdk/src/garden_settings.rs`: `GardenSettings::property_pages` reads `:property-pages/enabled?`.
- `crates/logseq-gardener-sdk/src/index/definition.rs` and `index/hover.rs`: `GardenIndex::destinations` and `GardenIndex::summary_at` answer a property key with its page.
- `crates/logseq-gardener-lsp` needs no change: its definition and hover handlers already pass these answers on. No new dependencies, and no change in codekiln's Neovim configuration.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`property-cp` in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L2026-L2042)
- [`extract-properties` in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L204-L223)
