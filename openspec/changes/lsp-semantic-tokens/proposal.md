## Why

In Neovim a garden page shows `#tag`, `((block id))`, `{{embed …}}` and `key::` lines as plain text: Tree-sitter's Markdown grammar knows none of them, and it colours `[[Page]]` as a Markdown link label. Logseq shows each as a link or a property, so in Neovim a reader cannot see at a glance where a page names another page or block. [Issue #819 — Color Logseq links, tags, block references and properties in Neovim with semantic tokens from lsg lsp](https://github.com/codekiln/logseq-gardener/issues/819) scopes this change.

## What Changes

- `IndexedDocument::syntax_tokens` returns, in source order and without overlaps, each link, tag, embed, block reference, block id, property key and planning date of a document, with what it is.
- `lsg lsp` advertises `semanticTokensProvider` with a legend of standard token types and answers `textDocument/semanticTokens/full` with one token for each.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the new answer.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the Logseq syntax of one document.
- `language-server`: semantic tokens.

## Impact

- `crates/logseq-gardener-sdk/src/index/tokens.rs` is new.
- `crates/logseq-gardener-lsp/src/features/tokens.rs` is new, with one line each in `dispatch.rs` and `capabilities.rs`.
- `tests/lsp_semantic_tokens.rs` checks the answer end to end.
- No new dependencies. codekiln's Neovim needs no change: Neovim asks for semantic tokens in a buffer whose server offers them.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [LSP 3.17 — Semantic Tokens](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_semanticTokens)
