## Why

In a Logseq buffer, reaching the next link means moving the cursor by hand and then typing `var`. A reader who wants to browse a page's links, as in a text browser, has no key for it. [Issue #1373 · Jump to and select the next or previous link in a Logseq buffer](https://github.com/codekiln/logseq-gardener/issues/1373) asks for one, as part of the Logseq workflows in LazyVim (#955) and the LazyVim Logseq book (#839).

## What Changes

- Add `]r` and `[r` in a Logseq graph buffer: move to the next or previous Logseq link and select the whole link, as `var` selects it. `r` matches `ir` and `ar`. Pressing the key again from the selection selects the following link.
- Add a server command, `lsg.links`, that lists each link in a document, so the plugin steps between the same links that `ar` selects, and never between lookalikes in code.
- Add `link_next` and `link_previous` to `keys` in `setup()`, each with a which-key description; `false` leaves the key unset.
- Add a lesson section to the LazyVim Logseq book that helps the learner use `]r`, `[r` and `var` together.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds a requirement for stepping between the links in a buffer.

## Impact

- `lua/lsg/link.lua`, `lua/lsg/init.lua` and `lua/lsg/keys.lua` in the Neovim plugin.
- `crates/logseq-gardener-lsp`: a new `lsg.links` command.
- A Neovim test that drives the keys through a real Neovim, and a Rust test for `lsg.links`.
- The LazyVim Logseq book in `logseq-gardener-docs/`.
