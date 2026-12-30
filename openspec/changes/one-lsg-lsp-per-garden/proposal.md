## Why

Each `lsg lsp` reads and indexes its whole garden, about 280 MB on logseq-encode-garden, so a second server for the same garden in one Neovim doubles that Neovim's cost for nothing. On 2026-12-21 one Neovim seemed to run two `lsg lsp` processes for one worktree ([Issue #1937 · Find why one Neovim started a second lsg lsp for the same garden](https://github.com/codekiln/logseq-gardener/issues/1937)). Nothing checks for this, so it could come back unnoticed.

## What Changes

- The plugin names a garden by the folder's real path, with symbolic links resolved, wherever it starts `lsg lsp`: for a page through `vim.lsp.enable`, and for the garden start screen. Two paths to one garden then give one client.
- `:checkhealth lsg` warns when two `logseq_gardener` clients serve one garden, naming the garden and the clients, and gives a command that stops the newer one by its id.
- A Neovim check fails when one Neovim has two `logseq_gardener` clients for one garden, after opening the garden through a symbolic link, starting the garden start screen's client, restarting the client with `:lsp restart`, and changing `logseq/config.edn`. It also fails when the restart leaves the old `lsg lsp` process running.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds a requirement that each garden has one `lsg lsp` client in a Neovim, whatever path names it, and that `:checkhealth lsg` warns when it has two.

## Impact

- `lua/lsg/server.lua`, `lua/lsg/dashboard.lua`, `lua/lsg/health.lua`.
- A new Neovim check, `tests/nvim/one_client.lua`, run by `mise run lsp:nvim-check`.
- No change to `lsg lsp` itself.
