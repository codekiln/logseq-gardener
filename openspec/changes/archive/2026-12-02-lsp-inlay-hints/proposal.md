## Why

In Neovim a block reference shows as `((66f1a2b0-0000-4000-8000-000000000001))`, and the reader learns what it says only by hovering it. Logseq shows the text of the referenced block in its place. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) lists this as its "Inlay hints" item, and [Issue #686 — Show a referenced block's text after each block reference in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/686) scopes the work.

## What Changes

- Add an SDK query that lists, for a range of one document, each block reference and block embed with the first line of the block it names.
- Answer `textDocument/inlayHint` with one hint after each of those references.
- Advertise `inlayHintProvider` in the `initialize` response.
- Show on the docs page `lsg/How To/Edit a Garden in Neovim` how to turn inlay hints on, and check a hint in `mise run lsp:nvim-check`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: gains the block hints query.
- `language-server`: gains inlay hints and advertises them.

## Impact

- New SDK module `crates/logseq-gardener-sdk/src/index/hints.rs`; `index/hover.rs` shares the lines of a block with it. New server module `features/inlay_hints.rs` in `crates/logseq-gardener-lsp`.
- The `initialize` response advertises one more provider.
- No new dependencies.
- New end-to-end test file `tests/lsp_inlay_hints.rs`.
- LazyVim turns inlay hints on for a server that advertises them, so codekiln's Neovim shows the hints once a release ships this, with no change to the dotfiles.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
