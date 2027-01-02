## Why

Logseq 0.10.15 names journals with `:journal/page-title-format`, and when a garden's `logseq/config.edn` lacks that key, with the older `:date-formatter` key ([`get-date-formatter`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/config.cljs#L70-L76)). `lsg` reads only the newer key, so a garden that still sets `:date-formatter` gets journal titles in `MMM do, yyyy` from `lsg` and in its own format from Logseq ([Issue #2591](https://github.com/codekiln/logseq-gardener/issues/2591)).

## What Changes

- `GardenSettings` reads `:date-formatter` as the journal title format when `:journal/page-title-format` is missing or `nil`.
- Everything that already uses the journal title format follows it: journal titles, completion, the Journals view, the published site and the live view's `host.getUserConfigs()`.
- A `:date-formatter` that is not a string, or has an unsupported token, falls back to `MMM do, yyyy` with a diagnostic naming `:date-formatter`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `journal-identity`: the journal title format falls back to `:date-formatter` before the default.

## Impact

- `crates/logseq-gardener-sdk/src/garden_settings.rs`: the parser and its tests.
- No API change: `GardenSettings::journal_title_format` keeps its type and meaning.
