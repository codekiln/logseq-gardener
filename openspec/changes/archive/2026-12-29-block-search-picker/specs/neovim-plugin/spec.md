## ADDED Requirements

### Requirement: Search the text of every block in a picker

`:Lsg blocks [words]` SHALL open a snacks.nvim picker titled `Search blocks` that runs `lsg.searchBlocks` with the typed text and the current buffer's document each time the text changes, starting with `words` typed when they are given. Each row SHALL show the block's text on one line, with each typed word highlighted, then its page and the first line of each block above it in parentheses, joined by ` › `, each parent cut to 32 characters. The picker SHALL preview the block's file, and Enter SHALL open the page at the block's first line with its folds open. When snacks.nvim is not installed, the command SHALL ask for the words with `vim.ui.input` when none are given and offer the blocks with `vim.ui.select`, and choosing one SHALL open it the same way. When the server lacks `lsg.searchBlocks`, the command SHALL say to update `lsg`. `:Lsg <Tab>` SHALL list `blocks`.

When the client attaches, the plugin SHALL map `<localleader>k` in normal mode to `:Lsg blocks`, with the which-key description `Search all blocks`, under the action name `blocks` of the option `keys`. The key's mnemonic: Logseq opens its search box with `mod+k`. `<localleader>k` SHALL be a key that neither LazyVim nor its extras map.

#### Scenario: Find a child block from another page

- **WHEN** LazyVim opens `pages/Fruit.md` of the fixture garden, the user types `\k` and then `cellar four`
- **THEN** the picker shows `Peel four [[Malus]] from the cellar.  (Recipes › Apple cake #[[multi word]] #swe…)` with `four` and `cellar` highlighted, and Enter opens `pages/Recipes.md` with the cursor on that block

#### Scenario: Without snacks.nvim

- **WHEN** Neovim without snacks.nvim runs `:Lsg blocks serves 8` on the fixture garden
- **THEN** `vim.ui.select` offers `Apple cake #[[multi word]] #sweet type:: recipe serves:: 8  (Recipes)`
