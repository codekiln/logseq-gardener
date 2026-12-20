## Why

Logseq 0.10.15 draws a line through a finished task, a block marked `DONE`, `CANCELED` or `CANCELLED` ([`common.css`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/common.css#L216-L221)), and lsg's Neovim plugin does the same. codekiln finds the line makes finished tasks harder to read in LazyVim and asked for a way to turn it off ([Issue #1310 · Add a Neovim option to show finished tasks without a line through](https://github.com/codekiln/logseq-gardener/issues/1310)). The line stays by default, as in Logseq, and a setting removes it. In [PR #1315 · docs(plugins): compare plugin systems and recommend lsg's first design](https://github.com/codekiln/logseq-gardener/pull/1315), we weighed making this a plugin and recommended a setting, because a personal look belongs in a setting. Neovim names highlight groups by file type, so the setting changes how every Markdown buffer draws a `deprecated` token, whichever language server marked it.

## What Changes

- A new `strikethrough` option in `require("lsg").setup()`, `true` by default. With `strikethrough = false`, the first line of a finished task shows without a line through it.
- Rust's and other file types' deprecated tokens keep their line.
- `lsg/How To/Edit a Logseq Graph in Neovim` documents the option with the others.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds the requirement "The `strikethrough` option turns the line through finished tasks on or off".

## Impact

- `lua/lsg/init.lua` and `lua/lsg/display.lua`: the option and the highlight group it clears.
- `tests/nvim/defaults.lua`, `tests/nvim/options.lua` and `tests/nvim/done_line.lua`, run by `mise run lsp:nvim-check`.
- `logseq-gardener-docs`: the Neovim how-to page and a journal entry.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
