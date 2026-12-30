## Context

LazyVim's keymap picker, `<leader>sk` from snacks.nvim, matches what a person types against each keymap's mode, keys, action and description. The plugin's descriptions said what each key does, such as `Today's journal`, with nothing that marks them as the plugin's. which-key already names the plugin's `<localleader>` group `logseq`.

## Goals / Non-Goals

**Goals:**

- One word typed in `<leader>sk` lists every keymap the plugin sets and no other.
- A test fails when a new keymap lacks the word.

**Non-Goals:**

- Changing any key, or the case of the text after the word.
- The items of the plugin's dashboard section, which snacks.nvim's dashboard draws as a menu with their own text.

## Decisions

### Start each description with `Logseq` and a space

LazyVim starts the descriptions of a plugin's keymaps with the plugin's name and a space: `Noice Last Message`, `Flash Treesitter`, `Sidekick Focus`, `Markdown Preview` (`lua/lazyvim/plugins/ui.lua`, `editor.lua`, `extras/ai/sidekick.lua`). We follow that form, without a colon, so the plugin's keymaps read like LazyVim's own in the picker and in which-key.

The word is `Logseq`, not `Lsg`:

- It matches the `logseq` group name which-key shows for `<localleader>`, so the reader learns one word for both.
- A reader knows the word from Logseq; `Lsg` is the command's name and a fuzzy match for `Lsp`, which let LazyVim's "Lsp Info" into the list.
- The word also says where the keymap comes from, which the book asks for on each key.

On a copy of logseq-encode-garden in LazyVim, `logseq` matched every row of the plugin's keymaps in `<leader>sk` and none of the others. The pull request records the counts.

### Set every keymap through one function

`lsg.keymap.set` calls `vim.keymap.set` with the description started with the word. A test reads the plugin's Lua files and fails when another file calls `vim.keymap.set`, `nvim_set_keymap`, `nvim_buf_set_keymap` or `Snacks.keymap`, or maps a `Snacks.toggle` without a description from `lsg.keymap`, and another checks every buffer-local keymap in a Logseq graph buffer, so a new keymap cannot skip the word. The display switches go through `Snacks.toggle`, which sets its own keymap; the plugin passes it the description with the word, and the buffer check covers it.

### Keep the switches' names

A switch's description becomes `Logseq Toggle Space Between Blocks`. Its `Snacks.toggle` name stays `Space Between Blocks`, so the messages and the which-key label that snacks.nvim builds from the name, such as `Enable Space Between Blocks`, read as before. A switch whose name already says Logseq, such as `Logseq Highlights`, gives its keymap a shorter name, so its description is `Logseq Toggle Highlights`.

## Risks / Trade-offs

- [which-key's `\` menu repeats Logseq on each line, under the `logseq` group] → LazyVim's `<leader>sn` menu does the same with Noice; the word keeps the description clear where the group is out of view, as in `<leader>sk`.
- [snacks.nvim also matches a keymap's source file path, so a Neovim set up inside a folder named for logseq-gardener matches more rows] → Only a setup whose plugin folder path contains the word sees this, such as `mise run nvim:try`'s profile inside a checkout. A usual install keeps plugins under Neovim's data folder.
