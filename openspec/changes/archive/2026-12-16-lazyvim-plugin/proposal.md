## Why

Since its first design in September 2026, `lsg` was meant to replace the Logseq desktop app with two front ends fed by one index: Neovim for editing and the published site for reading. The Neovim side never became a plugin. Each reader pastes Lua from the guide, and codekiln's own copy grew to 937 lines. On 2026-12-15 codekiln found that none of its garden keys load: the pasted Lua shares nvim-lspconfig's startup hook with other config, and lazy.nvim keeps only one of them, with no error. Issue #841 has asked since 2026-12-04 for a setup a LazyVim user installs in a few lines. A lazy.nvim plugin owns its own startup code, so other config can't replace it, and changing it means setting an option. Shipping it from the `lsg` repository keeps one version for both. The design's Context weighs the other places it could live.

## What Changes

- Add a Neovim plugin at the root of this repository, in `lua/lsg/` and `plugin/lsg.lua`. A LazyVim user installs it with one plugin spec, `{ "codekiln/logseq-gardener", version = "*", opts = {} }`, and gets every feature with its defaults.
- The plugin starts `lsg lsp` with Neovim's own `vim.lsp.config` and `vim.lsp.enable`, only in a folder that holds `logseq/config.edn`. It needs nothing from nvim-lspconfig.
- One `:Lsg` command with subcommands and completion, including `:Lsg status`, replaces the pasted `:LsgJournal`, `:LsgCopyBlockRef`, `:LsgTask`, `:LsgPriority`, `:LsgUnlinked` and `:LsgPages`. **BREAKING** for readers who pasted the guide's Lua: the guide drops it. The server keeps every command the pasted Lua calls, so the pasted Lua works until the reader switches.
- Default keys sit under `<localleader>`, `\` in LazyVim, only in a garden buffer, each with a which-key name and a mnemonic. Any key can be changed or turned off.
- Folding by block with `collapsed:: true` blocks closed, the grey text after a block reference, the namespace code lens, Logseq's highlight colours and Logseq's outline editing keys are on by default in a garden buffer, and saving a garden page skips LazyVim's Markdown formatter, which replaces Logseq's tabs.
- `:checkhealth lsg` reports whether `lsg` is installed, warns when it is older than the plugin, and says whether the server runs in the current buffer. The plugin requires Neovim 0.12.
- The plugin and `lsg` share each release's `vX.Y.Z` tag.
- `mise run lsp:nvim-check` and `mise run lsp:journeys` load the plugin from the checkout instead of copying Lua from the guide. A new check starts LazyVim with its Markdown extra, blink.cmp and a second spec that gives nvim-lspconfig an `init`, and fails unless the garden keys and defaults work there.
- The guide leads with the install spec and the key table. codekiln's dotfiles replace `lua/plugins/logseq-gardener.lua` with the install spec.

## Capabilities

### New Capabilities

- `neovim-plugin`: installing the plugin, starting the server, the `:Lsg` command, default keys and options, display and editing defaults in a garden buffer, the health check, and releasing the plugin with `lsg`.

### Modified Capabilities

- `language-server`: the Neovim requirements name the plugin's commands and keys instead of Lua on the guide page, and `lsp:nvim-check` and `lsp:journeys` load the plugin.

## Impact

- New files: `lua/lsg/*.lua`, `plugin/lsg.lua`, `lazy.lua`, `tests/nvim/`.
- Changed: `.mise/tasks/lsp/nvim-check`, `.mise/tasks/lsp/journeys`, `scripts/lsp/journeys.py`, `tests/journeys/*.lua`, the guide `lsg/How To/Edit a Garden in Neovim`, `lsg/Ref/Neovim Cheat Sheet`, the Neovim tutorial pages, and the CI workflow.
- The server needs no change for the plugin's core. `:Lsg page` needs the `lsg.openPage` and `lsg.pageNames` commands from the open PR #963.
- Release: release-plz already cuts a release when only Lua files change; the release-impact test gains that case.
- codekiln/dotfiles: `lua/plugins/logseq-gardener.lua` shrinks to the install spec, and the formatter block in `lua/config/autocmds.lua` goes, once a release carries every feature they hold.

## Citations

- [My/Principle/Prefer-Modular-Solutions](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Prefer-Modular-Solutions.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [Person/codekiln/GitHub/logseq-gardener](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Person___codekiln___GitHub___logseq-gardener.md), section Setbacks
- [Person/codekiln/GitHub/logseq-gardener/Project/Brief](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Person___codekiln___GitHub___logseq-gardener___Project___Brief.md)
