## Why

After a rename in `lsg lsp` merges two pages, Neovim closes the buffer of the deleted file and shows whichever buffer was open before it. The person then opens the merged page by hand to see where the blocks arrived. Logseq goes to the merged page. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #728 — Show the page that received the blocks after a merge in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/728) scopes this change.

## What Changes

- After a merge that was asked for from the renamed page's own document, `lsg lsp` sends `window/showDocument` for the page that received the blocks once the editor has deleted the renamed page's file.
- The docs page `lsg/How To/Edit a Garden in Neovim` says that Neovim shows the other page, and `mise run lsp:nvim-check` fails unless it does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a merge is followed by `window/showDocument` for the page that received the blocks.

## Impact

- `features/rename.rs` in `crates/logseq-gardener-lsp` remembers the merge it answered with, and `features/sync.rs` and `features/watch.rs` tell it when a document closed or a file was deleted. `features/commands.rs` shares the `window/showDocument` request that `lsg.openJournal` sends.
- No change to the SDK and no new dependencies.
- `tests/lsp_rename.rs` and `mise run lsp:nvim-check` gain cases.
- codekiln's Neovim needs no configuration change: Neovim announces `window.showDocument.support` and answers the request with its built-in handler.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
