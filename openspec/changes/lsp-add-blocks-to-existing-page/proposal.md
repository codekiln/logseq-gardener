## Why

Notes about a topic often start under a block in a journal after the topic's page exists. In Neovim, moving them to that page takes a yank, a paste at the end of the other file and a change of indentation. [PR #702 — turn a block into a page](https://github.com/codekiln/logseq-gardener/pull/702) offers `Turn into the page <name>` only when the page has no file, and [Issue #734 — Add nested blocks to a page that has a file in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/734) scopes the case of a page with a file, under the epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638).

## What Changes

- The SDK query that plans turning a block into a page also plans for a name that one other page or journal with a file answers to: the edit that adds the nested blocks to the end of that file.
- `lsg lsp` answers `textDocument/codeAction` with an action titled `Add to the page <title>`, or `Add to the journal <title>`, of the kind `refactor.extract`.
- The docs page `lsg/How To/Edit a Garden in Neovim` describes the action, and `mise run lsp:nvim-check` runs it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: the plan for turning a block into a page covers a page with a file.
- `language-server`: gains the code action that adds a block's nested blocks to a page with a file.

## Impact

- `GardenIndex::block_page` in `crates/logseq-gardener-sdk/src/index/block_pages.rs` answers for a page with a file, and `BlockPage` gains the field `append`.
- `features/code_actions.rs` in `crates/logseq-gardener-lsp` builds the edit to the page's file.
- A block named after a page with a file, which got no action before, now gets one.
- No new dependencies.
- `tests/lsp_code_actions.rs` and `mise run lsp:nvim-check` gain cases for the action.
- codekiln's Neovim needs no configuration change: LazyVim already binds `<leader>ca` to the code action menu.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
