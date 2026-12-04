## Context

`lsg lsp` answers `textDocument/semanticTokens/full` from the document's text and one garden setting, `GardenSettings::hidden_properties`, which holds the keys of `:block-hidden-properties`. A change to `logseq/config.edn` reaches the server from the client's file watcher or from the server's own, and `watch::changed` then calls `Server::load`, which reads the settings and every file again. After that it refreshes diagnostics and inlay hints, but nothing tells the client that its semantic tokens are out of date. Neovim fetches a buffer's tokens again only on `textDocument/didChange` or when the client attaches.

The LSP 3.17 request `workspace/semanticTokens/refresh` asks the client to fetch the tokens of every open document again. `features/inlay_hints.rs` already sends the inlay hint version of that request.

## Goals / Non-Goals

**Goals:**

- When a person saves `logseq/config.edn` with a changed `:block-hidden-properties`, open pages in Neovim take the new colours with no edit.
- An unrelated change to `logseq/config.edn` asks the client for nothing.

**Non-Goals:**

- Tokens of a document whose text changed. The client asks for those itself after `didChange`, and a file changed on disk without an open buffer has no tokens in the client.
- Unsaved edits to an open `logseq/config.edn` buffer. The server reads settings from disk only.

## Decisions

### Compare the hidden properties before and after the reload

The hidden properties are the only setting the tokens read. `watch::changed` keeps a copy of `hidden_properties` before `Server::load` and compares it afterwards. Computing the tokens of each open document before and after, as inlay hints do, would also catch a future setting that changes tokens, but it costs a token pass per open page for a request whose answer the client builds anyway. A later setting that affects tokens adds itself to the comparison.

### Ask only a client that can answer, and only with a page open

The server sends the request when the client's `initialize` announces `workspace.semanticTokens.refreshSupport`, as for inlay hints, and when `Server::buffers` holds a document; with nothing open there is nothing to colour again.

## What Neovim showed

In headless Neovim 0.12 with codekiln's LazyVim configuration and a release build of this branch, on a scratch garden whose `logseq/config.edn` held `{}` and whose `pages/Notes.md` wrote `- Pick [[Pear]]`, `secret:: 42` and `colour:: [[red]]`:

- Before the change, `vim.inspect_pos` drew `secret` and `colour` with `@lsp.type.property.markdown`.
- The check wrote `{:block-hidden-properties #{:secret}}` to `logseq/config.edn` and made no edit to the buffer. Within six seconds Neovim's `workspace/semanticTokens/refresh` handler ran once, `secret:: 42` drew `@lsp.type.comment.markdown`, and `colour` kept `@lsp.type.property.markdown`.
- The same check with the installed v0.0.88 got no request, and `secret` kept `@lsp.type.property.markdown`.

The token request itself does no new work, so its timing on the encode garden is as v0.0.88's.

## Risks / Trade-offs

- [A future setting that changes tokens is missed] → `tokens::refresh` documents that it compares only the hidden properties, beside the function that reads them.
- [The client's answer to the request is ignored] → The server's main loop already ignores answers to its own requests, as it does for `workspace/inlayHint/refresh`.

## Resolved Questions

### 1 - Does Neovim announce and handle the request?

Yes. Neovim 0.12's `protocol.make_client_capabilities` sets `workspace.semanticTokens.refreshSupport = true`, and its `workspace/semanticTokens/refresh` handler calls `vim.lsp.semantic_tokens` to fetch the tokens of the client's buffers again.

## Open Questions

None.
