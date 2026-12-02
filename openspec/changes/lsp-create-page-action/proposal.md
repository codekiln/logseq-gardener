## Why

In Neovim, a page that a link names gets its file only when the person follows the link, writes in the new buffer and comes back. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) lists code actions as later work, starting with one that creates the file for a page link, and [Issue #696 — Create the file of a page from a link to it in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/696) scopes it.

## What Changes

- Add an SDK query that lists the pages without a file that a range of a document names, each with the file Logseq would create.
- Answer `textDocument/codeAction` in `lsg lsp` with one action per such page. The action's edit creates the file and writes one empty bullet in it.
- Describe the action on the docs page `lsg/How To/Edit a Garden in Neovim`, and run it in `mise run lsp:nvim-check`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: gains the query for pages without a file in a range.
- `language-server`: gains the code action that creates a page's file.

## Impact

- New `crates/logseq-gardener-sdk/src/index/new_pages.rs` with `GardenIndex::new_pages`, and new `features/code_actions.rs` in `crates/logseq-gardener-lsp`.
- The `initialize` response gains `codeActionProvider`.
- No new dependencies.
- New end-to-end test file `tests/lsp_code_actions.rs`. The test client in `tests/lsp/client.rs` gains an option to leave file creation out of its capabilities.
- `scripts/lsp/perf.py` lists `create` among the resource operations it supports, so a measurement can ask for code actions.
- codekiln's Neovim needs no configuration change: LazyVim already binds `<leader>ca` to the code action menu.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
