## Why

A garden can name more property keys in `logseq/config.edn` with `:property/separated-by-commas`, and Logseq 0.10.15 then reads the plain text of those values as page names separated by commas, as it reads `tags::`. `lsg lsp` splits values only for `alias::`, `aliases::` and `tags::`, so in Neovim a name such as `Ann Lee` in `authors:: Ann Lee, Bo Chen` gets no colour, no definition and no reference, and completion offers no page name after the comma. [Issue #880 — Read the keys in :property/separated-by-commas as page names in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/880) scopes this change.

## What Changes

- `GardenSettings` reads `:property/separated-by-commas` into `comma_separated_properties`, a list of keys in lower case.
- The garden index records each bare name in the value of one of those keys as a page occurrence, as it does for `tags::`. Definition, references, highlights, rename, semantic tokens and the code action that creates a page follow from the occurrences.
- Completion in the value of one of those keys completes one page name of the list, as it does in `tags::`.
- When `logseq/config.edn` changes the keys, the server reads the garden again, as it already does for any change to the file, and asks the client for semantic tokens again.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` name the setting.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: page occurrences and completion in the values of the garden's comma-separated keys.
- `language-server`: the server passes the keys and refreshes semantic tokens when they change.

## Impact

- `crates/logseq-gardener-sdk/src/garden_config.rs` and `garden_settings.rs` read the setting.
- `crates/logseq-gardener-sdk/src/index/occurrences.rs`, `index/mod.rs` and `index/completion.rs` take the keys.
- `crates/logseq-gardener-lsp/src/features/completion.rs`, `tokens.rs` and `watch.rs` pass them and refresh tokens.
- Published sites and the other `lsg` commands read these values as before. No new dependencies. codekiln's Neovim needs no change.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`separated-by-commas?` and `parse-property-refs` in Logseq 0.10.15's `graph_parser/text.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/text.cljs#L141-L163)
- [`editable-linkable-built-in-properties` in Logseq 0.10.15's `graph_parser/property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/property.cljs#L46-L48)
- [`:property/separated-by-commas` in Logseq 0.10.15's config schema](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/schema/handler/common_config.cljc#L74)
