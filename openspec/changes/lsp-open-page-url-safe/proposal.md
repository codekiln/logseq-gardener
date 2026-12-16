## Why

A garden that sets `:lsg/url-safe-page-names true` wants every page name to work as a URL path, and `lsg lsp` warns about a page whose name does not. `:Lsg page` could still create such a page in one step, so the warning arrived only after the page existed. [Issue #962 · Offer the URL-safe name when :Lsg page creates a page](https://github.com/codekiln/logseq-gardener/issues/962) asks Neovim to offer the URL-safe name before the page is made.

## What Changes

- In a garden that sets `:lsg/url-safe-page-names true`, `lsg.openPage` answers a name that leads to no file and is not URL-safe with `unsafe` and `suggestion`, the suggested name or null, and shows no document.
- `lsg.openPage` takes a second argument, `{"keepName": true}`, that opens the typed name anyway.
- A page that already has a file opens whatever its name, and a garden without the setting opens every name as before.
- lsg's Neovim plugin asks with `vim.ui.select` between the suggested name and the typed one, then opens the choice.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `language-server`: `lsg.openPage` checks a new page's name against the garden's URL-safe rule, and the Neovim plugin asks which name to use.

## Impact

- `crates/logseq-gardener-lsp/src/features/commands.rs`: the check in `open_page`.
- `lua/lsg/commands.lua`: the prompt.
- `tests/lsp_pages.rs`, `tests/nvim/url_safe.lua` and `mise run lsp:nvim-check`.
- `lsg/How To/Edit a Garden in Neovim` describes the prompt.
