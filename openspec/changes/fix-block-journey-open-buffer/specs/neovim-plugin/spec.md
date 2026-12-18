## ADDED Requirements

### Requirement: Check block references in LazyVim's completion menu

`mise run nvim:lazyvim-check` SHALL also write a small Logseq graph, open its journal in the LazyVim of the same check, type `- See ((` and a block's words one key at a time, and read the menu that blink.cmp shows. For a block of the open journal with no id whose first words other blocks share, a block of another page with the same first words, a block with an id, and a block whose words hold punctuation, it SHALL fail unless the menu holds the block within the block's first three words, the block is selected after typing further words or `<C-n>`, `<CR>` writes `((id))` with the block's own id when it has one, the block's buffer or file holds that `id::`, `gd` on the reference moves to the block, and `<C-o>` returns to the reference. The check SHALL change no LazyVim key and no blink.cmp option. It SHALL report, without failing, whether the menu draws one line for two blocks that differ only past the label's width and whether the menu stays open through three `<C-n>` presses.

#### Scenario: A long block in the journal being typed into

- **WHEN** a person types `- See ((Today the Neovim guide` in a journal whose blocks begin `Today the Neovim`
- **THEN** the menu holds the block that writes no id, accepting it writes `((id))`, the journal holds that `id::` under the block, and `gd` and `<C-o>` go to the block and back

#### Scenario: The server stops offering a block of the open buffer

- **WHEN** a change makes `lsg lsp` leave out a block of the buffer being typed into
- **THEN** `mise run nvim:lazyvim-check` fails and names the block
