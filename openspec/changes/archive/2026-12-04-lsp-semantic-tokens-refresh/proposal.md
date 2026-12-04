## Why

Since [Issue #854 — Dim the properties a garden hides with :block-hidden-properties](https://github.com/codekiln/logseq-gardener/issues/854), `lsg lsp` dims a property line whose key the garden lists in `:block-hidden-properties`. When a person adds a key to that setting and saves `logseq/config.edn`, the server reads the garden again, but Neovim asks for semantic tokens only when a buffer changes, so an open page keeps its old colours until its next edit. [Issue #859 — Colour open pages again when logseq/config.edn changes their semantic tokens](https://github.com/codekiln/logseq-gardener/issues/859) scopes this change.

## What Changes

- After `lsg lsp` reads `logseq/config.edn` again, it sends one `workspace/semanticTokens/refresh` request when the garden's hidden properties changed, a document is open, and the client announced `workspace.semanticTokens.refreshSupport`.
- `lsg/How To/Edit a Garden in Neovim` says that open pages take the new setting when `logseq/config.edn` is saved.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a requirement to ask the client to fetch semantic tokens again.

## Impact

- `crates/logseq-gardener-lsp/src/features/tokens.rs` gets a `refresh` function, and `features/watch.rs` calls it after a settings reload.
- The test client in `tests/lsp/client.rs` gets an option for `workspace.semanticTokens.refreshSupport`.
- No new dependencies. codekiln's Neovim needs no change: Neovim 0.12 announces the capability and handles the request.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [LSP 3.17 — Semantic Tokens, `workspace/semanticTokens/refresh`](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#semanticTokens_refreshRequest)
- [Neovim 0.12 — `workspace/semanticTokens/refresh` handler in `handlers.lua`](https://github.com/neovim/neovim/blob/v0.12.0/runtime/lua/vim/lsp/handlers.lua)
