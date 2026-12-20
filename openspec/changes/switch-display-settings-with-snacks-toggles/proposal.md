## Why

A person writing in a Logseq page sometimes wants a quieter screen: no line through finished tasks, no page counts on namespace pages. LazyVim gives its own display settings `<leader>u` keys and snacks.nvim toggles, and snacks.nvim's Zen mode, `<leader>uz`, switches any registered toggle while Zen is open and puts it back after ([snacks.nvim zen.lua](https://github.com/folke/snacks.nvim/blob/main/lua/snacks/zen.lua)). lsg's settings could only be set once, in `setup()`, so Zen could not reach them and switching one meant editing the config and restarting. Registering them as toggles, with keys beside LazyVim's, lets a person switch them the way they switch spelling or wrapping, and lets Zen do it for them ([Issue #1363 · Register lsg's display settings as Snacks toggles, so Zen mode can switch them](https://github.com/codekiln/logseq-gardener/issues/1363)). Without snacks.nvim the keys still work, with a plain message in place of which-key's state.

## What Changes

- With snacks.nvim installed, lsg registers `Snacks.toggle` toggles with the ids `lsg_strikethrough`, `lsg_highlight` and `lsg_codelens`.
- In a Logseq graph buffer, `<leader>uX` switches the line through finished tasks and `<leader>uH` switches Logseq's highlights. The page counts have the key action `toggle_codelens`, with no default key.
- The `strikethrough` and `highlight` settings can change while Neovim runs, and keep their state when a colour scheme loads.
- A row in [Turn a Logseq feature into idiomatic LazyVim](https://github.com/codekiln/logseq-gardener/blob/main/.rulesync/rules/logseq-to-lazyvim.md) tells an agent to build a Logseq display switch, such as `t w` for wide mode, as an option in `setup()`, a `Snacks.toggle` with an `lsg_` id and a buffer-local `<leader>u` key.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds the requirement "Switch display settings while Neovim runs".

## Impact

- `lua/lsg/toggle.lua`, `lua/lsg/display.lua` and `lua/lsg/init.lua`.
- `tests/nvim/zen.lua`, run by `mise run nvim:lazyvim-check`.
- `.rulesync/rules/logseq-to-lazyvim.md`.
- `logseq-gardener-docs`: `lsg/How To/Edit a Logseq Graph in Neovim` and a journal entry.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
