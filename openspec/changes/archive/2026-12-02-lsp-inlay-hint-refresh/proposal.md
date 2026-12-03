## Why

In Neovim the text after a block reference goes out of date when the referenced block changes in another file. Neovim asks for a page's inlay hints when that page changes, so the hint keeps the old text until the next edit of the page that shows it. Logseq shows the referenced block's current text. [Issue #706 — Fetch inlay hints again when a referenced block changes in another file](https://github.com/codekiln/logseq-gardener/issues/706) scopes the work under the epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638).

## What Changes

- After each change to the index, the server compares the inlay hints of every open document with the hints that document had.
- When the hints of an open document changed and the client did not just change that document's text, the server sends `workspace/inlayHint/refresh`.
- The server sends the request only to a client that announces `workspace.inlayHint.refreshSupport`.
- The docs page `lsg/How To/Edit a Garden in Neovim` says that a hint follows the referenced block, and `mise run lsp:nvim-check` changes a referenced block in another buffer and checks the hint.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: asks the client to fetch inlay hints again.

## Impact

- `features/inlay_hints.rs` in `crates/logseq-gardener-lsp` gains the comparison, and `features/sync.rs` and `features/watch.rs` call it after they change the index. The server keeps the hints of each open document.
- No new dependencies and no change to the SDK.
- New end-to-end tests in `tests/lsp_inlay_hints.rs`; the test client announces `workspace.inlayHint.refreshSupport`.
- Neovim answers the request by fetching the hints of every visible buffer, so codekiln's Neovim needs no change to the dotfiles.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
