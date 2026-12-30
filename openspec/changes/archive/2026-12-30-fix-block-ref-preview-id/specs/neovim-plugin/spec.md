## MODIFIED Requirements

### Requirement: Check block references in LazyVim's completion menu

`mise run nvim:lazyvim-check` SHALL also write a small Logseq graph, open its journal in LazyVim, type `- See ((` and a block's words one key at a time, and read the menu that blink.cmp shows. It SHALL do this for a block of the open journal that has no id and shares its first words with other blocks, a block of another page with the same first words, a block with an id, and a block whose words hold punctuation.

The check SHALL pass for a block when the menu shows the block within its first three words, typing more words or pressing `<C-n>` selects it, `<CR>` writes `((id))` with the block's own id when it has one and leaves the cursor after the reference, the block's buffer or file holds that `id::`, `gd` on the reference moves to the block, and `<C-o>` returns to the reference. Otherwise the check SHALL fail and name the block.

The check SHALL also type `- See ((Today the Neovim`, press `<C-n>` three times, then `<Esc>`, and fail when the line holds a reference whose id no block holds after any of those keys.

The check SHALL change no LazyVim key and no blink.cmp option. It SHALL report, without failing, whether the menu draws one line for two blocks that differ only past the label's width, and whether the menu stays open through three `<C-n>` presses.

#### Scenario: A long block in the journal being typed into

- **WHEN** a person types `- See ((Today the Neovim guide` in a journal whose blocks begin `Today the Neovim`
- **THEN** the menu shows the block, which has no id yet; accepting it writes `((id))` in the line with the cursor after it, and an `id::` line with the same id under the block in the journal; and `gd` and `<C-o>` go to the block and back

#### Scenario: The server stops offering a block of the open buffer

- **WHEN** a change makes `lsg lsp` leave out a block of the buffer being typed into
- **THEN** `mise run nvim:lazyvim-check` fails and names the block

#### Scenario: Moving down the menu writes no id that no block holds

- **WHEN** a person types `- See ((Today the Neovim`, presses `<C-n>` three times and then `<Esc>` without accepting
- **THEN** after each key the line holds the typed text, or a reference to a block that has the id, and never a reference to an id no block holds
