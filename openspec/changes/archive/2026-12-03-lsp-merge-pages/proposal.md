## Why

Two pages about one subject are common in a garden: `Fruit` and `Fruits`, or a page and the name people kept linking before the page had a file. In Logseq, renaming one page to the other's name merges them. `lsg lsp` refuses that rename, so in Neovim the merge is done by hand: cut the blocks, paste them, delete the file and fix each link. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #723 — Merge two pages when a rename in lsg lsp targets a page that has a file](https://github.com/codekiln/logseq-gardener/issues/723) scopes this change.

## What Changes

- `GardenIndex::rename_page` plans a merge when the new name is the title of another page: the references get that page's title, the renamed page's blocks are added to the end of that page, and the renamed page's file is deleted.
- A name that no file answers to can be renamed to the title of a page. Its references then lead to that page.
- `lsg lsp` answers `textDocument/rename` with a workspace edit that holds a `delete` operation for the renamed page's file.
- The docs page `lsg/How To/Edit a Garden in Neovim` describes the merge, and `mise run lsp:nvim-check` runs one.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: a rename to the title of another page gives a plan that merges the two pages.
- `language-server`: the rename's workspace edit can delete a file, for an editor that advertises the `delete` resource operation.

## Impact

- `crates/logseq-gardener-sdk/src/index/rename.rs`: `RenamePlan` gains `merges`, `DocumentChange` gains `delete`, and `PageMerge` is new. The refusal `NameTaken` remains for a name that reaches another page through an alias.
- `features/rename.rs` in `crates/logseq-gardener-lsp` writes the `delete` operation.
- No new dependencies.
- `tests/lsp_rename.rs` and `mise run lsp:nvim-check` gain cases for the merge.
- codekiln's Neovim needs no configuration change: Neovim advertises the `delete` resource operation, and `grn` or `<leader>cr` starts the rename.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
