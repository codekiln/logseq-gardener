## Context

`lsg lsp` marks every semantic token on the first line of a finished task with the `deprecated` modifier. Neovim 0.12 draws a token's modifier with the group `@lsp.mod.<modifier>.<filetype>`, which falls back to `@lsp.mod.deprecated` and from there to `DiagnosticDeprecated`, a strikethrough. Neovim combines the attributes of every group on a character, so a second group with `strikethrough = false` cannot remove the line; the group that carries it has to change.

## Goals / Non-Goals

**Goals:**

- A person turns the line off with one option in `setup()`.
- A colour scheme or the person's own definition of the group still wins.

**Non-Goals:**

- Give published pages Logseq's `done`, `canceled` and `cancelled` classes, so a garden's `custom.css` changes the site too. [Issue #1311 · Give published tasks Logseq's done and canceled classes](https://github.com/codekiln/logseq-gardener/issues/1311) tracks it.

## Decisions

### Clear `@lsp.mod.deprecated.markdown`

With `strikethrough = false`, the plugin defines `@lsp.mod.deprecated.markdown` as an empty group with `default = true`, and defines it again after each `ColorScheme` event, because `:highlight clear` removes it. The empty group stops the fallback to `DiagnosticDeprecated` for Markdown only, so `@lsp.mod.deprecated.rust` and other file types keep the line.

Alternatives considered:

- Highlight lsg's deprecated tokens from `LspTokenUpdate` with a group of lsg's own. Neovim adds that group to the existing ones, so the line stays.
- A window highlight namespace with `nvim_win_set_hl_ns`, set on each window that shows a Logseq graph buffer. That scopes the change to lsg's buffers, but it replaces any namespace the person or another plugin set on the window and has to follow every buffer switch.

### Name the option `strikethrough`

The option names what it controls, and `true` matches Logseq. Following [Turn a Logseq feature into idiomatic LazyVim](../../../.rulesync/rules/logseq-to-lazyvim.md), the difference from Logseq is the value a person sets, `false`.

## Risks / Trade-offs

- [Another Markdown language server marks tokens `deprecated` outside a Logseq graph, and loses the line with `strikethrough = false`] → Marksman, the server LazyVim's Markdown extra starts, does not use the modifier. The documentation says the option applies to Markdown buffers.
