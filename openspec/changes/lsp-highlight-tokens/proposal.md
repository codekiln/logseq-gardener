## Why

Logseq draws `^^text^^` and `==text==` with a highlight background, so a reader there sees the marked words first. In Neovim the same text shows plain: Tree-sitter's Markdown grammar knows neither form, and `lsg lsp` sends no semantic token for it. [Issue #834 — Colour highlighted text, ^^text^^ and ==text==, in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/834) scopes this change.

## What Changes

- The SDK records each highlight's source range while it reads a document, from the parser's `Emphasis` nodes of the kind `Highlight`.
- `IndexedDocument::syntax_tokens` adds `Highlight` tokens that cover each highlight between the other tokens inside it, so no two tokens overlap.
- `lsg lsp` adds the `string` token type to its semantic token legend and sends each `Highlight` token as a `string`. On a finished task's first line a highlight has the `deprecated` modifier, as the rest of the line does.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the highlight colour.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: highlights among the syntax tokens.
- `language-server`: highlights in the semantic tokens.

## Impact

- `crates/logseq-gardener-sdk/src/index/occurrences.rs` and `mod.rs` keep each document's highlight ranges.
- `crates/logseq-gardener-sdk/src/index/tokens.rs` gets a `Highlight` kind and one helper that finds the gaps between tokens, which the finished-task code now shares.
- `crates/logseq-gardener-lsp/src/features/tokens.rs` gets one legend type.
- No new dependencies. codekiln's Neovim needs no change to see the colour.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`markdown_emphasis` in mldoc 1.5.7's `inline.ml`](https://github.com/logseq/mldoc/blob/b5a37f4adda2c9a12d810b382fac75dc0dae2b55/lib/syntax/inline.ml#L406-L427)
- [`mldoc` 1.5.7 in Logseq 0.10.15's `package.json`](https://github.com/logseq/logseq/blob/0.10.15/package.json)
- [LSP 3.17 — Semantic Tokens](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_semanticTokens)
