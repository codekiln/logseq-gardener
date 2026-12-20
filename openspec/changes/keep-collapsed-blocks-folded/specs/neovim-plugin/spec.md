## MODIFIED Requirements

### Requirement: Display defaults in a Logseq graph buffer

In a buffer with the `logseq_gardener` client, the plugin SHALL turn on each of these when its option is `true`, the default, and turn it off in that buffer when its option is `false`, including where LazyVim would turn it on:

- `fold`: set the buffer's windows to fold with `vim.lsp.foldexpr()`, and set them back after Neovim reads the file again, when LazyVim's `FileType` autocommand sets Tree-sitter's `foldexpr`. Set `foldlevel` to 99 only the first time a window shows the buffer. Close the fold of each block that has a `collapsed:: true` line once Neovim has the server's folds for the buffer's current text: when the client attaches, after Neovim reads the file again, and in a window that shows the buffer for the first time. Logseq 0.10.15 shows each such block folded every time it parses the file. Off, the windows fold with Tree-sitter's `foldexpr`.
- `inlay_hints`: enable inlay hints for the buffer; off, disable them for the buffer.
- `codelens`: enable code lenses for the buffer with `vim.lsp.codelens.enable` and answer the lens command `lsg.namespacePages` with the `:Lsg hierarchy` picker.
- `keep_format`: set `vim.b.autoformat` to `false` for the buffer, so saving leaves the file as written.
- `highlight`: draw the server's `string` semantic tokens with the group `LsgHighlight`, defined with `default = true` as a background of `#fef3ac` and text of `#262626` and defined again after each `ColorScheme` event.

Each setting SHALL be local to the buffer or its windows.

#### Scenario: Fold a block

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults and the fold on `- Apple cake #[[multi word]] #sweet` is closed
- **THEN** the lines of that block's children are inside the closed fold and the line `- Pear tart` is not

#### Scenario: A page opens with its collapsed block folded

- **WHEN** LazyVim opens a page whose block `- Fruit` has a `collapsed:: true` line and children, and whose block `- Open` has a child and no `collapsed::` line
- **THEN** the children of `- Fruit` are inside a closed fold and the child of `- Open` is not

#### Scenario: The collapsed block folds again after Neovim reads the page again

- **WHEN** another program saves that page and `:checktime` reads it again, with LazyVim's `FileType` autocommand setting Tree-sitter's `foldexpr`
- **THEN** the window folds with `vim.lsp.foldexpr()` and the children of `- Fruit` are inside a closed fold again

#### Scenario: Coming back to a page keeps its folds

- **WHEN** the reader opens a fold, edits another page in the same window, and comes back
- **THEN** the fold is still open

#### Scenario: A block reference's text

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults
- **THEN** `vim.lsp.inlay_hint.get()` holds one hint on the line of `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with the label `Store apart from [[Fruit/Pear]].`

#### Scenario: Turn folding off

- **WHEN** `setup` runs with `fold = false` and the plugin opens `pages/Recipes.md`
- **THEN** the window's `foldexpr` is `v:lua.vim.treesitter.foldexpr()`

#### Scenario: Save a page in LazyVim

- **WHEN** LazyVim with the `lang.markdown` extra saves an unchanged Logseq page indented with tabs
- **THEN** the file is unchanged
