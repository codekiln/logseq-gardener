## Why

An outline often grows under one block until it deserves its own page. In Neovim, moving it there takes a yank, a new file, a paste, a change of indentation and an edit of the block. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) lists code actions as later work, [PR #697 — create the file of a page from a link to it](https://github.com/codekiln/logseq-gardener/pull/697) added the first, and [Issue #701 — Turn a block into a page in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/701) scopes this one.

## What Changes

- Add an SDK query that plans turning the block at a range into a page: the page's name and file, the text of the new file and the edits to the block's document.
- Answer `textDocument/codeAction` in `lsg lsp` with an action of the kind `refactor.extract` that carries the plan as a workspace edit.
- Describe the action on the docs page `lsg/How To/Edit a Garden in Neovim`, and run it in `mise run lsp:nvim-check`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: gains the query that plans turning a block into a page.
- `language-server`: gains the code action that turns a block into a page.

## Impact

- New `crates/logseq-gardener-sdk/src/index/block_pages.rs` with `GardenIndex::block_page` and `BlockPage`.
- `features/code_actions.rs` in `crates/logseq-gardener-lsp` gains the action. The `initialize` response lists `refactor.extract` among `codeActionKinds`.
- A request whose `only` list holds `refactor` now also takes an action of a kind below it, as the Language Server Protocol orders kinds.
- No new dependencies.
- `tests/lsp_code_actions.rs` and `mise run lsp:nvim-check` gain cases for the action.
- codekiln's Neovim needs no configuration change: LazyVim already binds `<leader>ca` to the code action menu.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
