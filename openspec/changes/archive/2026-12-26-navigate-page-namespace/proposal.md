## Why

On a nested page such as `lsg/How-To/Run-a-Release`, Logseq keeps the page's place in its namespace in view: the title sits above the outline, and the page's Hierarchy section links each part of the name, so a person can go up a level or down to a child with one click. In Neovim with `lsg`, the title scrolls away, `\h` lists every page below the current one but none above it, and copying the page's full name means reading it off the file name. codekiln asked to take these hierarchy actions from the page itself in their Dec. 20 log, and [Issue #1374](https://github.com/codekiln/logseq-gardener/issues/1374) turns that into a reader journey. The design's Context compares a pinned title line, a picker and a side panel; this change takes the title line and the picker because LazyVim users already read a window's top line and choose from pickers.

## What Changes

- A garden buffer shows the page's full Logseq name on the window's top line (Neovim's `winbar`), so the name stays in view as the reader scrolls. A setup option and a `<leader>uB` switch turn it off.
- `\h` and `:Lsg hierarchy` open a picker rooted at the current page: its parent first, then the pages directly under it. Choosing a page opens it. Choosing a namespace that has no file shows that namespace's own picker and creates nothing.
- `\yp` and `:Lsg name` copy the page's full name, as Logseq writes it, even when the top line shortens it.
- `lsg lsp` gains a `lsg.namespace` command that answers with a page's parent and the pages directly under it, by page name, so a namespace with no file can be browsed.
- The heading outline and its keys stay as they are.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds the page-name top line and its switch, the parent-and-children picker behind `\h`, and the `\yp` copy key.
- `language-server`: adds the `lsg.namespace` command.

## Impact

- `lua/lsg/commands.lua`, `lua/lsg/keys.lua`, `lua/lsg/init.lua` and `lua/lsg/toggle.lua` change; `lua/lsg/winbar.lua` is new.
- `crates/logseq-gardener-lsp/src/features/commands.rs` adds `lsg.namespace`, built on the namespace index the code lens already uses.
- `tests/nvim/` gains a namespace test that drives the keys in real Neovim; the LSP crate gains unit tests for `lsg.namespace`.
- The book gains a short exercise, and `lsg/Ref/Neovim-Cheat-Sheet` lists the keys.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
