## ADDED Requirements

### Requirement: The `strikethrough` option turns the line through finished tasks on or off

Logseq 0.10.15 draws a line through the first line of a `DONE`, `CANCELED` or `CANCELLED` block ([`common.css`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/common.css#L216-L221)). `lsg lsp` marks the tokens on that line with the `deprecated` modifier, and Neovim draws that modifier with a line through it. When `strikethrough` is `true`, the default, the plugin SHALL leave `@lsp.mod.deprecated.markdown` as Neovim defines it, so Neovim draws the line. When `strikethrough` is `false`, the plugin SHALL define `@lsp.mod.deprecated.markdown` as an empty group with `default = true`, and define it again after each `ColorScheme` event, so Neovim draws the finished task's first line without the line through it. The `@lsp.mod.deprecated` groups of other file types SHALL keep the line.

#### Scenario: A finished task with the defaults

- **WHEN** Neovim opens `pages/Recipes.md` in the fixture Logseq graph with the plugin's defaults, and the test adds the line `- DONE Weigh the flour`
- **THEN** the server marks the line's tokens `deprecated`, and `@lsp.mod.deprecated.markdown` resolves to a group with strikethrough

#### Scenario: A finished task with the option off

- **WHEN** Neovim opens `pages/Recipes.md` in the fixture Logseq graph after `setup` runs with `strikethrough = false`, and the test adds the line `- DONE Weigh the flour`
- **THEN** the server marks the line's tokens `deprecated`, `@lsp.mod.deprecated.markdown` resolves to a group without strikethrough, and `@lsp.mod.deprecated.rust` still resolves to a group with strikethrough
