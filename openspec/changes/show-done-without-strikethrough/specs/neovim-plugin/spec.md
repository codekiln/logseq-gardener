## ADDED Requirements

### Requirement: Finished tasks without a line through

Logseq 0.10.15 draws the first line of a `DONE`, `CANCELED` or `CANCELLED` block with a line through it ([`block.css`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/block.css#L216-L220)). With the option `strikethrough` `true`, the default, the plugin SHALL leave Neovim's highlight of the server's `deprecated` token modifier, which strikes such a line through. With `strikethrough = false`, the plugin SHALL define `@lsp.mod.deprecated.markdown` as an empty group with `default = true`, and define it again after each `ColorScheme` event, so that line shows without a line through it. Deprecated tokens in other file types SHALL keep their line.

This requirement decides how a task looks, not which pages `lsg` knows, so the page cases of the Logseq parity rule do not apply.

#### Scenario: A finished task with the defaults

- **WHEN** the plugin opens `pages/Recipes.md` with its defaults and the line `- DONE Weigh the flour` is added
- **THEN** the server marks the line's tokens `deprecated`, and `@lsp.mod.deprecated.markdown` resolves to a group with strikethrough

#### Scenario: A finished task with the option off

- **WHEN** `setup` runs with `strikethrough = false`, the plugin opens `pages/Recipes.md` and the line `- DONE Weigh the flour` is added
- **THEN** the server marks the line's tokens `deprecated`, `@lsp.mod.deprecated.markdown` resolves to a group without strikethrough, and `@lsp.mod.deprecated.rust` still resolves to a group with strikethrough
