## Why

In Neovim, the lines that open and close a Logseq block, such as `#+BEGIN_QUERY` … `#+END_QUERY`, `#+BEGIN_NOTE` … `#+END_NOTE` or `#+BEGIN_SRC python` … `#+END_SRC`, look like the text around them, so a reader has to read each line to find where a query or a callout starts and ends. Logseq never shows these lines: it draws a query's results, an admonition box or a code block in their place. [Issue #865 — Colour the #+BEGIN_ and #+END_ lines of Logseq blocks in Neovim](https://github.com/codekiln/logseq-gardener/issues/865) scopes this change.

## What Changes

- The SDK records `#+BEGIN_NAME` and `#+END_NAME` of each block the parser reads from a `#+BEGIN_…` line: `SRC`, `EXAMPLE`, `QUOTE`, `EXPORT`, `COMMENT`, `QUERY` and any other name.
- `IndexedDocument::syntax_tokens` adds a `BlockDelimiter` token for each of them.
- `lsg lsp` sends each `BlockDelimiter` token as a `keyword`, the type a task marker already has, so the legend stays as it is.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the colour.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: block delimiters among the syntax tokens.
- `language-server`: block delimiters in the semantic tokens.

## Impact

- `crates/logseq-gardener-sdk/src/index/occurrences.rs` and `mod.rs` keep each document's block delimiters.
- `crates/logseq-gardener-sdk/src/index/tokens.rs` gets a `BlockDelimiter` kind.
- `crates/logseq-gardener-lsp/src/features/tokens.rs` maps that kind to `keyword`.
- No new dependencies. codekiln's Neovim needs no change to see the colour.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [`block_parse` in mldoc `b5a37f4`'s `block0.ml`](https://github.com/logseq/mldoc/blob/b5a37f4/lib/syntax/block0.ml#L79-L141)
- [Block rendering in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L3251-L3307)
- [LSP 3.17 — Semantic Tokens](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_semanticTokens)
