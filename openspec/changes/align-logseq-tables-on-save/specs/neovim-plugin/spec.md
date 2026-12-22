## ADDED Requirements

### Requirement: Format a Logseq page on save

In a buffer with the `logseq_gardener` client, the plugin SHALL ask that client alone to format the buffer before each save, with a timeout of one second, when the `format` option is `true`, the default. The plugin SHALL do so whatever `vim.b.autoformat` and `vim.g.autoformat` say, so a config that turns off Markdown formatting on save still gets aligned tables in a Logseq graph. A Markdown buffer outside a Logseq graph SHALL keep the editor's own behavior.

The plugin SHALL register a `Snacks.toggle` with the id `lsg_format` and the name `Format Logseq Page on Save` when snacks.nvim is installed, and map the key action `toggle_format` to `<leader>uP` in a Logseq graph buffer by default, P for page. The switch SHALL change `format` for every buffer. Without snacks.nvim the key SHALL flip the setting and report the new state, as the other switches do.

#### Scenario: A clean LazyVim formats a table on save

- **WHEN** LazyVim with only the `lsg` plugin added opens a page of a disposable Logseq graph, the user types a ragged table inside a bullet and runs `:w`
- **THEN** the saved table is aligned, every other line is as typed, and a second `:w` changes nothing

#### Scenario: A config that turns off Markdown format on save

- **WHEN** the config adds a `FileType` autocommand that sets `vim.b.autoformat = false` for Markdown, and the user saves a page with a ragged table
- **THEN** the saved table is aligned

#### Scenario: Markdown outside a garden

- **WHEN** LazyVim saves a Markdown file outside a Logseq graph that holds a ragged table
- **THEN** the `lsg` plugin formats nothing, and LazyVim's own formatters run as they would without the plugin

#### Scenario: Turn format on save off

- **WHEN** the user presses `<leader>uP` in a Logseq graph buffer and saves a page with a ragged table
- **THEN** the file is saved as typed, and `Snacks.toggle.get("lsg_format")` reports off

### Requirement: Route conform.nvim to `lsg lsp` in a Logseq graph buffer

When `keep_format` is `true` and conform.nvim is installed, the plugin SHALL make conform format a Logseq graph buffer with the `logseq_gardener` client alone, by wrapping conform's `formatters_by_ft.markdown` entry in a function that returns no formatter and the client's name in such a buffer, and the original entry in any other buffer. Wrapping SHALL happen once, however many times the client attaches. So LazyVim's `<leader>cf` SHALL align a graph buffer's tables and run no other Markdown formatter there.

#### Scenario: `<leader>cf` in a graph buffer

- **WHEN** LazyVim with the `lang.markdown` extra opens a tab-indented page holding a ragged table and the user presses `<leader>cf`
- **THEN** the table is aligned and every tab stays

#### Scenario: `<leader>cf` outside a graph

- **WHEN** the same LazyVim opens a Markdown file outside a Logseq graph
- **THEN** `require("conform").list_formatters_to_run()` lists the formatters LazyVim's Markdown extra configures

## MODIFIED Requirements

### Requirement: Display defaults in a Logseq graph buffer

In a buffer with the `logseq_gardener` client, the plugin SHALL turn on each of these when its option is `true`, the default, and turn it off in that buffer when its option is `false`, including where LazyVim would turn it on:

- `fold`: fold the buffer's windows with `vim.lsp.foldexpr()`. When Neovim reads the file again and LazyVim's `FileType` autocommand switches the windows to Tree-sitter's `foldexpr`, switch them back to `vim.lsp.foldexpr()`. Set `foldlevel` to 99 only the first time a window shows the buffer, so the folds the user opened or closed stay that way when they come back to the page. Close the fold of each block that has a `collapsed:: true` line whenever Neovim has the server's folds for the buffer's current text: when the client attaches, after Neovim reads the file again, and when a window shows the buffer for the first time. Logseq 0.10.15 does the same: it reads `collapsed:: true` each time it parses the file ([graph_parser/block.cljs#L587-L591](https://github.com/logseq/logseq/blob/0.10.15/deps/graph-parser/src/logseq/graph_parser/block.cljs#L587-L591)) and hides the children of a collapsed block ([components/block.cljs#L1706-L1714](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.cljs#L1706-L1714)). Off, the windows fold with Tree-sitter's `foldexpr`.
- `inlay_hints`: enable inlay hints for the buffer; off, disable them for the buffer.
- `codelens`: enable code lenses for the buffer with `vim.lsp.codelens.enable` and answer the lens command `lsg.namespacePages` with the `:Lsg hierarchy` picker.
- `keep_format`: set `vim.b.autoformat` to `false` for the buffer, so LazyVim runs none of its Markdown formatters on save and the file keeps its tabs. Format on save with `lsg lsp` follows the `format` option instead.
- `highlight`: draw the server's `string` semantic tokens with the group `LsgHighlight`, defined with `default = true` as a background of `#fef3ac` and text of `#262626` and defined again after each `ColorScheme` event.

Each setting SHALL be local to the buffer or its windows.

#### Scenario: Fold a block

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults and the fold on `- Apple cake #[[multi word]] #sweet` is closed
- **THEN** the lines of that block's children are inside the closed fold and the line `- Pear tart` is not

#### Scenario: A page opens with its collapsed block folded

- **WHEN** LazyVim opens a page whose block `- Fruit` has a `collapsed:: true` line and children, and whose block `- Open` has a child and no `collapsed::` line
- **THEN** the children of `- Fruit` are inside a closed fold and the child of `- Open` is not

#### Scenario: A collapsed block folds again after another program changes the page

- **WHEN** LazyVim shows a page whose block `- Fruit` has a `collapsed:: true` line and children, another program saves the page, and `:checktime` reads it again with LazyVim's `FileType` autocommand setting Tree-sitter's `foldexpr`
- **THEN** the window folds with `vim.lsp.foldexpr()` and the children of `- Fruit` are inside a closed fold

#### Scenario: A fold the user opened stays open when the user comes back to the page

- **WHEN** LazyVim shows a page whose block `- Fruit` has a `collapsed:: true` line and children, the user opens the fold of `- Fruit` with Neovim's own `zo`, which leaves the line in the file, then opens another page in the same window and goes back to the first page
- **THEN** the fold of `- Fruit` is still open

#### Scenario: A block reference's text

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults
- **THEN** `vim.lsp.inlay_hint.get()` holds one hint on the line of `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with the label `Store apart from [[Fruit/Pear]].`

#### Scenario: Turn folding off

- **WHEN** `setup` runs with `fold = false` and the plugin opens `pages/Recipes.md`
- **THEN** the window's `foldexpr` is `v:lua.vim.treesitter.foldexpr()`

#### Scenario: Save a page in LazyVim

- **WHEN** LazyVim with the `lang.markdown` extra saves an unchanged Logseq page indented with tabs
- **THEN** the file is unchanged

