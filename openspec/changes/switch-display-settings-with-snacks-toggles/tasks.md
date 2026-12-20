## 1. Switches

- [x] 1.1 Let `display.set_strikethrough` and `display.set_highlight` change their highlight groups while Neovim runs, and reapply them after `ColorScheme`
- [x] 1.2 Add `lua/lsg/toggle.lua`, which registers the `Snacks.toggle` toggles when snacks.nvim is installed and maps their keys in Logseq graph buffers
- [x] 1.3 Add `toggle_strikethrough = "<leader>uX"`, `toggle_highlight = "<leader>uH"` and `toggle_codelens = false` to the default keys

## 2. Tests

- [x] 2.1 Add `tests/nvim/zen.lua` to `mise run nvim:lazyvim-check`: the toggle ids, both keys, and Zen switching the page counts and the line
- [x] 2.2 Run `mise run lsp:nvim-check` to confirm the plugin without snacks.nvim is unchanged

## 3. Documentation

- [x] 3.1 Document the keys, the ids and the Zen example in `lsg/How To/Edit a Logseq Graph in Neovim`
- [x] 3.2 Add a display-switch row to `.rulesync/rules/logseq-to-lazyvim.md`
- [x] 3.3 Add a journal entry for the day
