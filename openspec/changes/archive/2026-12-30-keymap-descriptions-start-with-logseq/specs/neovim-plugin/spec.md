## ADDED Requirements

### Requirement: Every keymap description starts with Logseq

Every keymap the plugin sets SHALL have a description that starts with `Logseq` and a space, as LazyVim starts the descriptions of a plugin's keymaps with the plugin's name. This SHALL hold for the keys in a Logseq graph buffer, the fold keys, the outline keys, the display switches, and the keys of the Journals view, the query results buffer and the flashcard review window. Where this spec gives a key's description, such as `Today's journal` for `<localleader>jj`, the key's description SHALL be that text after `Logseq `, so `<localleader>jj` is described as `Logseq Today's journal`. A description SHALL name Logseq only once, so `]r` is `Logseq Next link` and `<leader>uH` is `Logseq Toggle Highlights`. Typing `logseq` in LazyVim's keymap picker, `<leader>sk`, SHALL then list every keymap the plugin sets. In a LazyVim whose plugins sit under Neovim's data folder, as lazy.nvim installs them, it SHALL list no keymap from LazyVim or its plugins.

#### Scenario: A key in a Logseq graph buffer

- **WHEN** the `logseq_gardener` client attaches to a buffer with the default options
- **THEN** `<localleader>jj` is described as `Logseq Today's journal`, `]r` as `Logseq Next link`, and `zc` as `Logseq Close fold (writes collapsed::)`

#### Scenario: Every buffer-local keymap the plugin sets

- **WHEN** the `logseq_gardener` client attaches to a buffer with the default options
- **THEN** every buffer-local keymap in that buffer, in Normal, Insert, Visual, Select and Operator-pending mode, has a description that starts with `Logseq `, except the keymaps Neovim's own runtime sets, such as the Markdown ftplugin's `[[` and the `K` Neovim maps for hover

#### Scenario: A display switch

- **WHEN** snacks.nvim is installed and the client attaches to a buffer
- **THEN** `<leader>uW` is described as `Logseq Toggle Space Between Blocks`, and without snacks.nvim it has the same description

#### Scenario: Finding the keymaps in LazyVim

- **WHEN** a person in a LazyVim whose plugins sit under Neovim's data folder opens a Logseq graph page, presses `<leader>sk` and types `logseq`
- **THEN** the picker lists each keymap the plugin set in that buffer, and none of LazyVim's
