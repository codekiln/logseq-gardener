## MODIFIED Requirements

### Requirement: Neovim shows a block reference's text

The page `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` SHALL say that the plugin shows a referenced block's text in place of the reference, with the reference's id on the cursor's line, and how to turn that off. `mise run lsp:nvim-check` SHALL fail unless, with the plugin's defaults, Neovim holds the hint of the referenced block's first line for the block embed in `pages/Recipes.md`.

#### Scenario: A hint in Neovim

- **WHEN** the task opens `pages/Recipes.md` with the plugin's defaults
- **THEN** `vim.lsp.inlay_hint.get()` holds one hint, on the line of `{{embed ((66f1a2b0-0000-4000-8000-000000000002))}}`, with the label `Store apart from [[Fruit/Pear]].`
