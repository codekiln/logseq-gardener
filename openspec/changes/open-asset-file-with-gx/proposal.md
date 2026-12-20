## Why

A click on a link to a file in Logseq, such as `[report](../assets/report.pdf)`, opens the file in the app the system uses for it. In Neovim, `gx` takes the destination `../assets/report.pdf` and resolves it from Neovim's working directory, so from the graph's folder it points outside the graph and fails. The Logseq Desktop audit found the gap in [Issue #955 · Audit what Logseq Desktop can do that Neovim with lsg can't](https://github.com/codekiln/logseq-gardener/issues/955), and [Issue #1354 · Open a linked file with gx from any working directory, as Logseq opens it](https://github.com/codekiln/logseq-gardener/issues/1354) asks for the fix.

## What Changes

- `textDocument/documentLink` also answers one link for each link or image whose destination is a file in the garden's `assets/` folder and that exists, targeting the file's `file:` URI. The link covers the whole link or image and has the tooltip `Open assets/<path>`.
- Neovim's `gx` already asks the language server for document links first, so `gx` on such a link opens the file from any working directory. No plugin change is needed.
- The Neovim guide and cheat sheet name the key.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: a new requirement for the asset file links.

## Impact

`crates/logseq-gardener-lsp/src/features/links.rs`, the end-to-end test `tests/lsp_links.rs`, and the Neovim guide and cheat sheet in `logseq-gardener-docs/`.
