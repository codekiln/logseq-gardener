## Why

At the bottom of a namespace page, Logseq lists the pages under it in a Hierarchy section. lsg showed that list only in the hover on a link to the page, so while editing the page itself there was no way to see or reach its pages (#1034). codekiln chose a code lens.

## What Changes

- The server offers `textDocument/codeLens`. On the first line of a page with pages under it, the lens reads `N pages under <name>`, counting the rows the hover's Hierarchy shows, and runs `lsg.namespacePages`.
- A new `lsg.namespacePages` command takes a page's URI and returns each page under it with its name, URI, a range at its start, and whether its file exists.
- The Neovim guide adds `:LsgPages` and a client handler for the command, and `mise run lsp:nvim-check` checks them.
- The namespace journey checks the lens on the namespace's own page.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: a namespace code lens, the `lsg.namespacePages` command, the journey's lens step and the guide's `:LsgPages`.

## Impact

The SDK's `namespace_lens`, the server's code lens handler and command, `tests/lsp_code_lens.rs`, `tests/journeys/namespace_hierarchy.lua`, `scripts/lsp/journeys.py`, `.mise/tasks/lsp/nvim-check`, the Neovim guide and the Journeys page.
