## Why

Logseq writes an `id::` line under each block that another block references and a `collapsed:: true` line under each folded block, and its block view shows neither. In Neovim the same lines look like any other property: `lsg lsp` colours the key as a property and an `id::` value as a block reference, so the lines a Logseq reader never sees stand out among the block's text. [Issue #849 — Dim the properties Logseq hides, such as id:: and collapsed::, in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/849) scopes this change.

## What Changes

- `IndexedDocument::syntax_tokens` marks each property line whose key Logseq 0.10.15 hides, such as `id`, `collapsed`, `heading` or `created-at`, as one `HiddenProperty` token from the key to the end of the value, in place of the tokens inside the line.
- `lsg lsp` sends each `HiddenProperty` token as a `comment`, the type it already sends for a finished task's text. The legend does not change.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the dimmed lines.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: an `id::` line is no longer a key and a `Block` value among the syntax tokens; hidden property lines are one token each.
- `language-server`: hidden property lines in the semantic tokens.

## Impact

- `crates/logseq-gardener-sdk/src/index/tokens.rs` gets a `HiddenProperty` kind and the list of hidden keys.
- `crates/logseq-gardener-lsp/src/features/tokens.rs` maps the new kind to `comment`.
- No new dependencies. codekiln's Neovim needs no change to see the dimmed lines.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`hidden-built-in-properties` in Logseq 0.10.15's `property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/property.cljs#L68-L79)
- [`hidden-properties` in Logseq 0.10.15's `frontend/util/property.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/util/property.cljs#L18-L24)
- [LSP 3.17 — Semantic Tokens](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_semanticTokens)
