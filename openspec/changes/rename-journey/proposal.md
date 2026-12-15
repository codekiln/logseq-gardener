## Why

The Journeys page lists renaming a page as untested (#1104). Rename is checked on the rename fixture garden and in `lsp:nvim-check`, not on a real garden, where a page's links sit in many files, in property values and under namespaces.

## What Changes

- `mise run lsp:journeys` runs a fourth journey, `tests/journeys/rename_a_page.lua`: on a copy of the garden it writes a link to a sampled page in today's journal, renames the page at the link with `vim.lsp.buf.rename`, runs `:wall`, and checks that the old file is gone, the new link leads to a file, no page or journal links the old name, and they link the new name at least as often as they linked the old one.
- The journey samples pages with a file that the latest journals link and that the garden links at most fifty times, leaving out pages on the same namespace path as one it took.
- The Journeys reference page marks the journey as passing and describes its steps.

## Capabilities

### New Capabilities

### Modified Capabilities

- `language-server`: a rename journey.

## Impact

`scripts/lsp/journeys.py`, `tests/journeys/rename_a_page.lua`, and the Journeys reference page.
