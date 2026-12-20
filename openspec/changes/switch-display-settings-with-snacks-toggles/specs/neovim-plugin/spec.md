## ADDED Requirements

### Requirement: Switch display settings while Neovim runs

The plugin SHALL let a person switch the line through finished tasks, Logseq's highlights and the page counts on namespace pages while Neovim runs:

- When `require("snacks")` succeeds, `setup` SHALL register a `Snacks.toggle` for each, with the ids `lsg_strikethrough`, `lsg_highlight` and `lsg_codelens`. Without snacks.nvim, `setup` SHALL register nothing and need nothing more.
- In a Logseq graph buffer, the plugin SHALL map the key actions `toggle_strikethrough` to `<leader>uX` and `toggle_highlight` to `<leader>uH` by default, and `toggle_codelens` to no key. Each key SHALL flip its switch, through `Snacks.toggle` when snacks.nvim is installed.
- `lsg_strikethrough` and `lsg_highlight` SHALL change the setting for every buffer and keep it after a `ColorScheme` event. Turning either on SHALL restore the definition its highlight group had before it was turned off. `lsg_codelens` SHALL switch the page counts on namespace pages in the current buffer.

#### Scenario: Toggle ids with snacks.nvim

- **WHEN** LazyVim with snacks.nvim opens `pages/Recipes.md` in the fixture Logseq graph
- **THEN** `Snacks.toggle.get` returns a toggle for `lsg_codelens`, `lsg_highlight` and `lsg_strikethrough`

#### Scenario: Keys switch the line and the highlight

- **WHEN** a person presses `<leader>uX` and then `<leader>uX` again in that buffer
- **THEN** `@lsp.mod.deprecated.markdown` resolves without strikethrough after the first press and with it after the second, and `<leader>uH` does the same for `LsgHighlight`, which comes back with Logseq's colours

#### Scenario: Zen switches settings while it is open

- **WHEN** `Snacks.zen` opens with `toggles = { lsg_codelens = false, lsg_strikethrough = false }` and then closes
- **THEN** the page counts are off and finished tasks show no line while Zen is open, and both are on again after it closes
