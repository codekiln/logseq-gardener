## Why

In Neovim, a task's `:LOGBOOK:` drawer stays open: `zc` on the `:LOGBOOK:` line closes the whole block, and a page that opens with the settings in `lsg/How To/Edit a Garden in Neovim` shows every `CLOCK:` line. Logseq 0.10.15 shows each drawer folded under its `:NAME:` line until someone opens it. [Issue #874 — Fold Logseq drawers such as :LOGBOOK: in Neovim](https://github.com/codekiln/logseq-gardener/issues/874) scopes this change.

## What Changes

- `textDocument/foldingRange` answers one range per drawer that spans more than one line, from its opening line to `:END:`, with the opening line as the collapsed text.
- A drawer's range has the kind `region`, so `vim.lsp.foldclose("region")` in the documented settings closes every drawer when a page opens.
- The `lsg lsp` help, `lsg/How To/Edit a Garden in Neovim` and `lsg/Ref/Command Line` describe the drawer folds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: folding ranges for drawers, and drawers among the `region` ranges.

## Impact

- `crates/logseq-gardener-lsp/src/features/folding.rs` reads the drawers the index already keeps for each document.
- No new dependencies. codekiln's Neovim needs no change: its settings already close `region` folds when a page opens.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [Drawer rendering with `ui/foldable` and `:default-collapsed? true` in Logseq 0.10.15's `block.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L3199-L3210)
- [LSP 3.17 — Folding Range Request](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/#textDocument_foldingRange)
