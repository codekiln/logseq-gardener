## Why

A Logseq macro such as `{{query (task TODO)}}`, `{{renderer :todomaster}}` or `{{video https://…}}` is drawn in Logseq as what it renders, a query table or a video, so it stands apart from the block's text. In Neovim the same macro looks like the words around it: Tree-sitter's Markdown grammar has no rule for `{{…}}`, and `lsg lsp` colours only the page or block inside `{{embed …}}`, as one token over the whole macro. [Issue #844 — Colour Logseq macros such as {{query …}} in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/844) scopes this change.

## What Changes

- The SDK records the opening braces and name of each macro the parser reads, such as `{{query`, and its closing braces.
- `IndexedDocument::syntax_tokens` adds a `Macro` token for each of those ranges. The `Page` or `Block` token of an embed covers only the link inside it, so `{{embed [[Pear]]}}` has `{{embed`, `[[Pear]]` and `}}` as tokens of their own.
- `lsg lsp` adds the `function` token type to its semantic token legend and sends each `Macro` token as a `function`.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the macro colour.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: macros among the syntax tokens.
- `language-server`: macros in the semantic tokens.

## Impact

- `crates/logseq-gardener-sdk/src/index/occurrences.rs` and `mod.rs` keep each document's macro delimiters.
- `crates/logseq-gardener-sdk/src/index/tokens.rs` gets a `Macro` kind and narrows an embed's token to its link.
- `crates/logseq-gardener-lsp/src/features/tokens.rs` gets one legend type.
- No new dependencies. codekiln's Neovim needs no change to see the colour.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`macro` in mldoc 1.5.7's `inline.ml`](https://github.com/logseq/mldoc/blob/b5a37f4adda2c9a12d810b382fac75dc0dae2b55/lib/syntax/inline.ml#L977-L1020)
- [`mldoc` 1.5.7 in Logseq 0.10.15's `package.json`](https://github.com/logseq/logseq/blob/0.10.15/package.json)
- [LSP 3.17 — Semantic Tokens](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_semanticTokens)
