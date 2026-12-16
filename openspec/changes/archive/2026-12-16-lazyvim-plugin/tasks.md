## 1. Plugin core

- [x] 1.1 Add `lua/lsg/init.lua` with `setup(opts)`, the option defaults, and the augroup `lsg`
- [x] 1.2 Start the server with `vim.lsp.config` and `vim.lsp.enable`, with the garden `root_dir` and the `cmd` option
- [x] 1.3 Add `plugin/lsg.lua` and `lua/lsg/commands.lua` with `:Lsg` and the subcommands `journal`, `hierarchy`, `unlinked`, `status`, `ref`, `embed`, `task` and `priority`, their completion, and the warnings for a buffer without the client and for an older `lsg`
- [x] 1.4 Add `lua/lsg/keys.lua` with the default keys, the `keys` option and the which-key groups, set on `LspAttach`
- [x] 1.5 Add `lua/lsg/health.lua`, reading the plugin's version from `Cargo.toml`, and one top-level module, `lsg`
- [x] 1.6 Change `mise run lsp:nvim-check` to load the plugin from the checkout and run its checks through `:Lsg` and the keys, and add checks for the warnings, the key options and a Markdown file outside a garden
- [x] 1.7 Add `mise run nvim:lazyvim-check`: LazyVim at a pinned commit with `lang.markdown`, blink.cmp, the install spec from the checkout and a second spec that gives nvim-lspconfig an `init`
- [x] 1.8 Run `nvim:lazyvim-check` in CI and cache LazyVim's plugins
- [x] 1.9 Add a plugin-only `🩹 fix` case to `mise run release:impact-test`

## 2. Display and editing defaults

- [x] 2.1 `fold`: fold with `vim.lsp.foldexpr()` and close `collapsed:: true` blocks after the first folding answer
- [x] 2.2 `inlay_hints` and `codelens`, with the `lsg.namespacePages` lens command
- [x] 2.3 `highlight`: `LsgHighlight` on the server's `string` tokens
- [x] 2.4 `keep_format`: `vim.b.autoformat = false`
- [x] 2.5 `editing`: `comments` and `formatoptions`, `<Tab>` and `<S-Tab>`, `<A-j>` and `<A-k>`, and the `gq` wrap, moved from the dotfiles file into `lua/lsg/outline.lua`
- [x] 2.6 `hide_path_source`: the optional blink.cmp spec in `lazy.lua`
- [x] 2.7 Add headless tests in `tests/nvim/` for each default and for turning it off, and add each default to `nvim:lazyvim-check`

## 3. Open or create a page

- [x] 3.1 Rebase PR #963 and keep its server commands `lsg.openPage` and `lsg.pageNames`; drop its guide Lua
- [x] 3.2 Add `:Lsg page` with completion, and the keys `<localleader>p` and `<localleader>P`
- [x] 3.3 Offer the URL-safe name when `:Lsg page` creates a page, for #962, once PR #960 merges. Done in [PR #1139 · ask before :Lsg page makes a page whose name is not URL-safe](https://github.com/codekiln/logseq-gardener/pull/1139), under the change `lsp-open-page-url-safe`.

## 4. Docs and journeys

- [x] 4.1 Rewrite `lsg/How To/Edit a Garden in Neovim` to lead with the install spec, the key table and the options
- [x] 4.2 Update `lsg/Ref/Neovim Cheat Sheet` and the Neovim tutorial pages to the default keys
- [x] 4.3 Load the plugin in `mise run lsp:journeys` and change `tests/journeys/*.lua` to `:Lsg`
- [x] 4.4 Show the plugin's install spec in the README's First use section, since the README has no layout section, and run `assess-readme-style` and `assess-readme-purpose`

## 5. Dotfiles

- [x] 5.1 Once a release carries every row of the design's migration table, replace codekiln's `lua/plugins/logseq-gardener.lua` with the install spec and remove the formatter block from `lua/config/autocmds.lua`, in a dotfiles pull request. Done in [codekiln/dotfiles#540 · install lsg's Neovim plugin in place of the pasted Lua](https://github.com/codekiln/dotfiles/pull/540). The formatter block stays, because it stops format-on-save for every Markdown file, and the plugin's `keep_format` covers garden buffers only.
