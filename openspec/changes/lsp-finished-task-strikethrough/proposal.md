## Why

In a garden page in Neovim, a `DONE` block looks like a `TODO` block apart from the colour of its marker. Logseq strikes the first line of a finished task through and fades it, so a reader there sees at a glance which tasks are left. [Issue #829 — Strike through the first line of a finished task in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/829) scopes this change.

## What Changes

- `IndexedDocument::syntax_tokens` marks every token on the first line of a `DONE`, `CANCELED` or `CANCELLED` block as finished, and adds `Text` tokens for the text between them.
- `lsg lsp` adds the `deprecated` token modifier and the `comment` token type to its semantic token legend, gives every finished token that modifier, and sends each `Text` token as a `comment`.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the struck-through line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the first line of a finished task among the syntax tokens.
- `language-server`: finished tasks in the semantic tokens.

## Impact

- `crates/logseq-gardener-sdk/src/index/tokens.rs` gives `SyntaxToken` a `finished` field and `TokenKind` a `Text` kind.
- `crates/logseq-gardener-lsp/src/features/tokens.rs` gets one legend type and one modifier.
- `tests/lsp_semantic_tokens.rs` checks the modifier end to end.
- No new dependencies. codekiln's Neovim needs no change.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [`build-block-title` in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1930-L1969)
- [`.done`, `.canceled` and `.cancelled` in Logseq 0.10.15's `common.css`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/common.css#L216-L220)
- [LSP 3.17 — Semantic Tokens](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_semanticTokens)
