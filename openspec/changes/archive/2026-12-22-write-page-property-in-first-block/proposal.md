## Why

To give a page properties in Neovim, a person types `gg`, `O` and then `Ctrl-u` to delete the `- ` that `O` writes, because a page property has no dash. Logseq Desktop needs no such key: a property typed in a page's first block becomes the page's properties. Lesson 07 of the LazyVim Logseq book had to teach the extra `Ctrl-u`, and [Issue #1465 · Write a page property without deleting a bullet first, as Logseq's first block does](https://github.com/codekiln/logseq-gardener/issues/1465) asks the plugin to remove it.

## What Changes

- In a Logseq graph buffer, typing `key:: ` at the start of the page's first block drops the line's `- `, so the line becomes a page property, as Logseq 0.10.15 writes it.
- Lesson 07 drops its `Ctrl-u` step, and the Properties page of the Logseq Desktop in Neovim audit says how to start a page's properties.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds a requirement that a property typed on a page's first block drops the block's `- `.

## Impact

- `lua/lsg/outline.lua`: insert-mode autocommands in a Logseq graph buffer, which the `editing` option turns on.
- `tests/nvim/outline.lua`: steps for the new behaviour.
- Docs: lesson 07 and `lsg/Ref/Logseq-Desktop-in-Neovim/Properties`.
