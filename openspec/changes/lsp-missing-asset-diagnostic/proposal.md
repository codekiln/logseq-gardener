## Why

In Neovim, a link or an image to an asset file that is gone looks the same as one that works, and Logseq shows a broken image for it. `lsg lsp` already reports block references without a block and page embeds without a file. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) covers editing a garden in Neovim, and [Issue #713 — Warn about a link to an asset file that does not exist in lsg lsp](https://github.com/codekiln/logseq-gardener/issues/713) scopes this warning.

## What Changes

- The index records, for each document, the links and images whose destination names a file in the garden's `assets/` folder, read as Logseq reads them.
- A document's problems gain a warning for each such link whose file does not exist.
- `lsg lsp` watches `assets/` and publishes diagnostics again when a file there is created or deleted.
- The docs page `lsg/How To/Edit a Garden in Neovim` lists the warning, and `mise run lsp:nvim-check` checks it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: records links to asset files and reports the ones whose file is missing.
- `language-server`: watches `assets/` and keeps the warnings current.

## Impact

- `crates/logseq-gardener-sdk/src/index/occurrences.rs` gains `AssetLink` and `asset_file`, `IndexedDocument` gains `asset_links`, and `ProblemKind` gains `MissingAsset`. Code that matches on `ProblemKind` needs the new arm.
- `GardenIndex::problems` asks the file system once for each asset link of the document.
- The watcher registration in `crates/logseq-gardener-lsp/src/features/watch.rs` gains the pattern `assets/**`, and the server's own watcher follows `assets/`.
- No new dependencies.
- codekiln's Neovim needs no configuration change: LazyVim shows the warning as it shows the other diagnostics.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
