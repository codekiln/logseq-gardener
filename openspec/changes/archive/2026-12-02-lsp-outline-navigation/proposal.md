## Why

In Neovim, a Logseq page is one long outline, and `lsg lsp` gives no way to fold a block with its children, jump between blocks or find a page by a fuzzy name. Logseq does all three in its own editor. The epic [Issue #638 — Edit a Logseq garden in Neovim through a language server, lsg lsp](https://github.com/codekiln/logseq-gardener/issues/638) lists them as its "Outline navigation" item, and [Issue #671 — Navigate the block outline in lsg lsp: folding, document symbols and page search](https://github.com/codekiln/logseq-gardener/issues/671) scopes the work.

## What Changes

- Add an SDK query that lists the blocks of one document as a tree, with each block's source range, the range of its children, its first line without the dash, its heading level and whether it writes `collapsed:: true`.
- Add an SDK query that ranks pages and journals for a typed name, with `search::fuzzy_score`, and returns each match with its file and the alias that matched.
- Answer `textDocument/foldingRange` with one range per block that spans more than one line, and one for the page properties before the first bullet. A block that writes `collapsed:: true` gets the text `collapsed` in `collapsedText`.
- Answer `textDocument/documentSymbol` with the block outline as nested symbols.
- Answer `workspace/symbol` with ranked pages and journals.
- Advertise the three providers in the `initialize` response.
- Show on the docs page `lsg/How To/Edit a Garden in Neovim` how to fold with `vim.lsp.foldexpr()` and how to list symbols, and check folding in `mise run lsp:nvim-check`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `garden-index`: gains the outline tree query and the page search query.
- `language-server`: gains folding ranges, document symbols and workspace symbols, and advertises them.

## Impact

- New SDK module `crates/logseq-gardener-sdk/src/index/outline.rs`; new server modules `features/folding.rs` and `features/symbols.rs` in `crates/logseq-gardener-lsp`.
- The `initialize` response advertises three more providers.
- No new dependencies.
- New end-to-end test file `tests/lsp_outline.rs`.
- codekiln's dotfiles can switch Markdown folding in a garden to `vim.lsp.foldexpr()` once a release ships this.

## Citations

- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
