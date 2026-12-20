## MODIFIED Requirements

### Requirement: Fold keys write the fold to the page

With `fold` on, in a buffer with the `logseq_gardener` client, the plugin SHALL map `zc`, `zo`, `za`, `zC`, `zO`, `zA`, `zM` and `zR` in normal mode for that buffer. Each key SHALL run Neovim's own command with its count, and SHALL have its own description that names that command in the words of `:help fold-commands` and ends with `(writes collapsed::)`: `Close fold`, `Open fold`, `Toggle fold`, `Close folds recursively`, `Open folds recursively`, `Toggle folds recursively`, `Close all folds` and `Open all folds` for `zc`, `zo`, `za`, `zC`, `zO`, `zA`, `zM` and `zR`. After it, for each block with children whose own fold is visible in the current window, the plugin SHALL write `collapsed:: true` when that fold is closed and remove the block's `collapsed::` line when it is open. A block inside its parent's closed fold, and a block with no fold yet, SHALL keep its line as it is.

The plugin SHALL write the line after the block's first line and the property lines that follow it, indented by the block's indentation plus two spaces, where Logseq 0.10.15 writes it. A block without children SHALL get no line. The edit SHALL be an ordinary buffer edit with its own undo step. Before it runs a key, the plugin SHALL wait up to one second for the server's folding answer to the buffer's current version, so a key pressed right after an edit acts on folds that match the text.

The page `lsg/How To/Edit a Logseq Graph in Neovim` SHALL say which keys write the fold, where the line goes, and that a click in the fold column writes nothing. `mise run lsp:nvim-check` SHALL check each scenario below.

#### Scenario: Each fold key says what it does

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults
- **THEN** `zA` is described as `Toggle folds recursively (writes collapsed::)`, and no two fold keys share a description

#### Scenario: Close a block with children

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults and `zc` runs on the line `- Apple cake #[[multi word]] #sweet`
- **THEN** a line of two spaces and `collapsed:: true` follows the line `serves:: 8`, and the fold at `- Apple cake` is still closed after the server's next folding answer

#### Scenario: Undo and open

- **WHEN** `u` runs after that `zc`, and later `zc` and `zo` run on the same block
- **THEN** the page holds no `collapsed::` line after each step

#### Scenario: Close a nested block

- **WHEN** `zc` runs on the nested block `- Peel four [[Malus]] from the cellar.`, indented by one tab
- **THEN** a line of a tab, two spaces and `collapsed:: true` follows that line

#### Scenario: Close and open every block

- **WHEN** `zM` runs with the nested block already closed, and then `zR` runs
- **THEN** after `zM` each top-level block with children has the line and the nested block keeps its own, and after `zR` the page holds no `collapsed::` line

#### Scenario: A block without children

- **WHEN** `zc` runs on a block that has a property line and no children
- **THEN** the page is unchanged
