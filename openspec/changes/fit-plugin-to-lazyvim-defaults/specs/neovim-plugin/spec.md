## ADDED Requirements

### Requirement: Keep Marksman and markdownlint out of a Logseq graph's buffers

Unless the option `exclude_markdown_tools` is `false`, a `markdown` buffer in a Logseq graph SHALL get no Marksman client and no diagnostics from LazyVim's `markdownlint-cli2` linter. `setup` SHALL set the `root_dir` of the server `marksman` with `vim.lsp.config`, to a function that calls `on_dir` only for a buffer outside a Logseq graph, with the root found from Marksman's `root_markers`. `lazy.lua` SHALL hold an optional spec for `mfussenegger/nvim-lint` that sets LazyVim's `condition` for the linter `markdownlint-cli2` to false for a file in a Logseq graph. A Markdown buffer outside a Logseq graph SHALL keep both tools as LazyVim sets them.

#### Scenario: A page of a Logseq graph in LazyVim

- **WHEN** LazyVim with the `lang.markdown` extra opens `pages/Recipes.md` in the fixture Logseq graph
- **THEN** a `logseq_gardener` client is attached to the buffer and no `marksman` client is
- **AND** the buffer has no diagnostic whose source is `markdownlint`

#### Scenario: A Logseq graph in a subfolder of a repository

- **WHEN** LazyVim opens a page of a Logseq graph whose folder sits inside a git repository
- **THEN** no `marksman` process starts for that buffer

#### Scenario: A Markdown file beside a Logseq graph

- **WHEN** LazyVim opens a Markdown file in a git repository, with no `logseq/config.edn` at or above the file
- **THEN** a `marksman` client attaches with the repository's root as its root
- **AND** the `markdownlint-cli2` linter runs for the buffer

#### Scenario: Turn the option off

- **WHEN** `setup` runs with `exclude_markdown_tools = false` and LazyVim opens a page of a Logseq graph
- **THEN** a `marksman` client attaches to the buffer beside `logseq_gardener`

#### Scenario: A config without Marksman or nvim-lint

- **WHEN** a config with neither nvim-lspconfig nor nvim-lint calls `require("lsg").setup()` and opens a page of a Logseq graph
- **THEN** Neovim reports no error and the buffer's only client is `logseq_gardener`

### Requirement: Tell another config which Logseq graph a buffer is in

`require("lsg").garden_root(bufnr)` SHALL return the folder at or above the buffer that holds `logseq/config.edn`, or nil when there is none. It SHALL use the test that decides where `lsg lsp` starts.

#### Scenario: A buffer in a Logseq graph

- **WHEN** a config calls `require("lsg").garden_root(bufnr)` for the buffer of `pages/Recipes.md` in the fixture Logseq graph
- **THEN** the call returns the fixture Logseq graph's folder

#### Scenario: A buffer outside a Logseq graph

- **WHEN** a config calls `require("lsg").garden_root(bufnr)` for a Markdown file with no `logseq/config.edn` at or above it
- **THEN** the call returns nil

#### Scenario: A config with its own Marksman root

- **WHEN** a config sets its own `root_dir` for `marksman`, and that function returns without calling `on_dir` when `garden_root` returns a folder
- **THEN** no `marksman` client attaches to a page of a Logseq graph

### Requirement: Default keys meet no LazyVim key

With LazyVim's `mapleader`, Space, and LazyVim's `maplocalleader`, `\`, no key in the table of `Default keys in a Logseq graph buffer` SHALL equal a key that LazyVim or its `lang.markdown` extra maps in a Markdown buffer, start one, or extend one.

#### Scenario: The default keys

- **WHEN** LazyVim with the `lang.markdown` extra opens a Markdown file outside a Logseq graph
- **THEN** `mapcheck` returns nothing for each default key in normal mode, and for the task and priority keys in visual mode

#### Scenario: A new default lands on a LazyVim key

- **WHEN** a change makes `<leader>ca`, LazyVim's code action key, the default key of an action
- **THEN** `mise run nvim:lazyvim-check` fails and names the key

## MODIFIED Requirements

### Requirement: Health check

`:checkhealth lsg` SHALL report whether `lsg` is on `PATH`, the version `lsg --version` prints beside the plugin's version, read from `version` in the plugin's `Cargo.toml`, whether Neovim is 0.12 or newer, whether the current buffer is in a Logseq graph, and whether a `logseq_gardener` client is attached to it. It SHALL warn when `lsg` is older than the plugin. It SHALL warn when `vim.g.maplocalleader` equals `vim.g.mapleader`, saying that the plugin's `<localleader>` keys then share their first key with the `<leader>` menus, and naming the `keys` option. It SHALL warn when a `marksman` client is attached to a Logseq graph buffer while `exclude_markdown_tools` is on.

#### Scenario: Matching versions

- **WHEN** `lsg --version` prints the version in the plugin's `Cargo.toml` and `:checkhealth lsg` runs in a page of a Logseq graph
- **THEN** every item reports OK

#### Scenario: An older lsg

- **WHEN** the plugin's `Cargo.toml` says `0.0.130` and `lsg --version` prints `0.0.128`
- **THEN** `:checkhealth lsg` warns that `lsg` is older than the plugin

#### Scenario: lsg is missing

- **WHEN** `lsg` is not on `PATH`
- **THEN** `:checkhealth lsg` reports an error that names `mise use -g github:codekiln/logseq-gardener` as one way to install it

#### Scenario: The local leader equals the leader

- **WHEN** a config sets `vim.g.maplocalleader = " "` in LazyVim and `:checkhealth lsg` runs
- **THEN** the report warns that the plugin's keys share Space with the `<leader>` menus
- **AND** its advice gives the line `vim.g.maplocalleader = "\\"`, the file `lua/config/options.lua`, and a `keys` option entry that moves a single key

#### Scenario: LazyVim's leader keys

- **WHEN** `:checkhealth lsg` runs in LazyVim with its default leader keys
- **THEN** the report holds no warning about the local leader

#### Scenario: Another config replaced Marksman's root

- **WHEN** a config sets its own `root_dir` for `marksman` that starts it in a Logseq graph, and `:checkhealth lsg` runs in a page of a Logseq graph
- **THEN** the report warns that Marksman is attached to the buffer
- **AND** its advice gives a `root_dir` function that calls `require("lsg").garden_root`, ready to paste, and names `:lsp stop marksman` to stop Marksman in the running session

### Requirement: Check the plugin inside LazyVim

`mise run nvim:lazyvim-check` SHALL start LazyVim at a pinned commit in a temporary config folder with the `lang.markdown` extra, blink.cmp, the install spec loading the plugin from the checkout and a second spec that gives nvim-lspconfig an `init`, open a page of a copy of the fixture Logseq graph, and fail unless the client attaches, `\jj` opens today's journal, `<Tab>` in insert mode indents a block with its children, the window folds with `vim.lsp.foldexpr()`, and saving the unchanged page leaves its file unchanged. It SHALL also fail unless the page of a Logseq graph has no `marksman` client, a Markdown file beside the Logseq graph has a `marksman` client, nvim-lint's `condition` for `markdownlint-cli2` is false for the page of a Logseq graph and true for the file beside it, and no default key meets a LazyVim key. CI SHALL run the task.

#### Scenario: Run the check

- **WHEN** a contributor runs `mise run nvim:lazyvim-check`
- **THEN** the task reports each check and exits with status 0

#### Scenario: Another init replaces the plugin's setup

- **WHEN** a change makes the plugin's keys depend on nvim-lspconfig's `init`
- **THEN** the task fails

#### Scenario: Marksman starts in a Logseq graph

- **WHEN** a change removes the plugin's `root_dir` for `marksman`
- **THEN** the task fails and says that Marksman attached to the page of a Logseq graph
