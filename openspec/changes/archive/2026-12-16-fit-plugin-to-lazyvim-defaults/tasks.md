## 1. Decisions

- [x] 1.1 codekiln answers Open Question 1 in `design.md`, on keeping the keys; if the answer differs from the recommendation, revise the design, the delta spec and these tasks before any code changes
- [x] 1.2 codekiln answers Open Question 2 in `design.md`, on `exclude_markdown_tools`; if the answer is no, remove the option's requirement, its checks and group 2, and tell the dotfiles change `converge-nvim-on-lazyvim-defaults` to keep its garden test for Marksman
- [x] 1.3 Copy each answer into the Decision section of Issue #1137 and Issue #1143, with a link to this change

## 2. Keep Marksman and markdownlint out of a garden buffer

- [x] 2.1 Add the option `exclude_markdown_tools`, default `true`, to `lua/lsg/init.lua`
- [x] 2.2 In `lua/lsg/server.lua`, set `root_dir` for `marksman` with `vim.lsp.config` when the option is on: no `on_dir` call for a garden buffer, and the root found from Marksman's `root_markers` elsewhere
- [x] 2.3 Add the optional `mfussenegger/nvim-lint` spec to `lazy.lua`, with a `condition` for `markdownlint-cli2` that a small module in `lua/lsg/` answers
- [x] 2.4 Export `garden_root(bufnr)` from `lua/lsg/init.lua`
- [x] 2.5 Add cases to `tests/nvim/` for the option on and off, for `garden_root`, and for a config with neither nvim-lspconfig nor nvim-lint

## 3. Health check

- [x] 3.1 Warn in `lua/lsg/health.lua` when `vim.g.maplocalleader` equals `vim.g.mapleader`, with advice that gives the line `vim.g.maplocalleader = "\\"`, the file `lua/config/options.lua` and a `keys` option entry
- [x] 3.2 Warn when a `marksman` client is attached to a garden buffer while the option is on, with advice that gives a ready-to-paste `root_dir` function calling `require("lsg").garden_root` and names `:lsp stop marksman`
- [x] 3.3 Add a case for each warning and for LazyVim's default leader keys

## 4. Check inside LazyVim

- [x] 4.1 Give Marksman a stand-in server in `mise run nvim:lazyvim-check` and read markdownlint's `condition` from nvim-lint, in place of installing both with Mason (see the design)
- [x] 4.2 Check that the garden page has no `marksman` client and markdownlint's `condition` is false for it, and that a Markdown file beside the garden has a `marksman` client
- [x] 4.3 Check with `mapcheck`, in a Markdown buffer outside a garden, that no default key meets a LazyVim key
- [x] 4.4 Confirm the check fails when the `root_dir` for `marksman` is removed and when a default key is set to `<leader>ca`

## 5. Documents

- [x] 5.1 In `lsg/How To/Edit a Garden in Neovim`, add `exclude_markdown_tools` to the options, say what a config with its own Marksman `root_dir` calls, show the line for nvim-lint outside LazyVim, and say what to expect when the local leader equals the leader
- [x] 5.2 In `lsg/Ref/Neovim Cheat Sheet`, say that a garden buffer shows `lsg lsp`'s diagnostics only
- [x] 5.3 Add an entry to the docs journal of the day of each pull request
- [x] 5.4 Create or reuse the cleanup sub-issue for each implementation pull request, recording the pull request and the change name `fit-plugin-to-lazyvim-defaults` Cleanup: [Issue #1151 · Sync and archive fit-plugin-to-lazyvim-defaults](https://github.com/codekiln/logseq-gardener/issues/1151).

## 6. Verify and hand over

- [x] 6.1 Run `openspec validate fit-plugin-to-lazyvim-defaults --strict`, `mise run lsp:nvim-check` and `mise run nvim:lazyvim-check`
- [x] 6.2 After the release that carries the option, comment on [codekiln/dotfiles](https://github.com/codekiln/dotfiles) change `converge-nvim-on-lazyvim-defaults` with the release tag, so its Marksman tasks can start
- [x] 6.3 Close Issue #1137 and Issue #1143 when their pull requests merge
