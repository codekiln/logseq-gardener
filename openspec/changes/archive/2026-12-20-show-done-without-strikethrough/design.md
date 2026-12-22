## Context

`lsg lsp` marks every semantic token on the first line of a finished task with the `deprecated` modifier. Neovim 0.12 draws a token's modifier with the group `@lsp.mod.<modifier>.<filetype>`, which falls back to `@lsp.mod.deprecated` and from there to `DiagnosticDeprecated`, a strikethrough. Neovim combines the attributes of every group on a character, so a second group with `strikethrough = false` cannot remove the line; the group that carries it has to change.

## Goals / Non-Goals

**Goals:**

- A person turns the line off with one option in `setup()`.
- A colour scheme or the person's own definition of the group still wins.

**Non-Goals:**

- Give published pages Logseq's `done`, `canceled` and `cancelled` classes, so a garden's `custom.css` changes the site too. [Issue #1311 · Give published tasks Logseq's done and canceled classes](https://github.com/codekiln/logseq-gardener/issues/1311) tracks it.

## Decisions

### Empty Neovim's Markdown highlight for `deprecated` tokens, so code keeps its line

With `strikethrough = false`, the plugin defines `@lsp.mod.deprecated.markdown` as an empty group with `default = true`, and defines it again after each `ColorScheme` event, because `:highlight clear` removes it. The empty group stops the fallback to `DiagnosticDeprecated` for Markdown only, so `@lsp.mod.deprecated.rust` and other file types keep the line.

Alternatives considered:

- Highlight lsg's deprecated tokens from `LspTokenUpdate` with a group of lsg's own. Neovim adds that group to the existing ones, so the line stays.
- A window highlight namespace with `nvim_win_set_hl_ns`, set on each window that shows a Logseq graph buffer. That scopes the change to lsg's buffers, but it replaces any namespace the person or another plugin set on the window and has to follow every buffer switch.

### Name the option `strikethrough`

The option names what it controls. `strikethrough = true`, the default, draws the line as Logseq does. A person who finds the line hard to read sets `strikethrough = false`. codekiln's choice to offer that difference from Logseq is recorded as `# Decision: Finished tasks without a line through in Neovim` on [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md), added in [PR #877 · docs(pref): record the decision to show finished tasks without a line through in lsg](https://github.com/codekiln/logseq-encode-garden/pull/877).

## Risks / Trade-offs

- [With `strikethrough = false`, Neovim also drops the line from a `deprecated` token that another Markdown language server marks outside a Logseq graph] → Marksman, the server LazyVim's Markdown extra starts, marks no token `deprecated`. `lsg/How-To/Edit-a-Logseq-Graph-in-Neovim` says that `false` reaches every Markdown file.
