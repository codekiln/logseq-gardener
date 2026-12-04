## Why

Since [PR #850 — dim the properties Logseq hides, such as id:: and collapsed::](https://github.com/codekiln/logseq-gardener/pull/850), `lsg lsp` dims each property line whose key is on Logseq's built-in hidden list. A garden can hide more keys with `:block-hidden-properties` in `logseq/config.edn`, and Logseq 0.10.15 leaves those lines out of the block view as well. In Neovim they still look like every other property. [Issue #854 — Dim the properties a garden hides with :block-hidden-properties in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/854) scopes this change.

## What Changes

- `IndexedDocument::syntax_tokens_hiding` takes the garden's extra hidden keys and marks a line with one of them as one `HiddenProperty` token, as `syntax_tokens` already does for Logseq's own list. `syntax_tokens` stays and hides only Logseq's own list.
- `lsg lsp` passes the keys from `GardenSettings::hidden_properties`, so a line whose key the garden hides is a `comment`. The server already reads `logseq/config.edn` again when the file changes.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` name the setting.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: syntax tokens that also hide the garden's own keys.
- `language-server`: the semantic tokens dim the keys of `:block-hidden-properties`.

## Impact

- `crates/logseq-gardener-sdk/src/index/tokens.rs` gets `syntax_tokens_hiding`.
- `crates/logseq-gardener-lsp/src/features/tokens.rs` calls it with the garden's settings.
- No new dependencies. codekiln's Neovim needs no change.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`hidden-properties` in Logseq 0.10.15's `frontend/util/property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L18-L24)
- [`properties-hidden?` in Logseq 0.10.15's `frontend/util/property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L32-L37)
- [`:block-hidden-properties` in Logseq 0.10.15's config template](https://github.com/logseq/logseq/blob/0.10.15/src/resources/templates/config.edn#L317)
