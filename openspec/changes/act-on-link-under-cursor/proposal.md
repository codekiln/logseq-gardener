## Why

A person who has just linked a page in Logseq often wants to copy that link to paste somewhere else, or to see what links to the page. In a Logseq graph buffer, nothing in lsg selects or copies the link under the cursor: Vim's `ya[` copies `[Page]` with one pair of brackets, the whole `[[Page]]` takes `2ya[`, and a tag has no text object at all. The actions lsg already offers on a link, such as opening it, listing its references and creating its page, sit on LSP keys a person has to know. codekiln asked for this in their [2026-12-20 lsg log](https://codekiln.github.io/logseq-encode-garden/#/page/lsg%2FLog%2F26%2F12%2F20-Sun), and [Issue #1296 · Select, copy and act on the Logseq link under the cursor in normal mode](https://github.com/codekiln/logseq-gardener/issues/1296) tracks it.

## What Changes

- A person types `yar` to copy the whole link under the cursor, `[[Page]]`, `#tag`, `#[[Page]]` or `((id))`, and `yir` to copy the page name or the id inside it. Every operator works the same way, such as `var` to select the link and `cir` to change the page it names.
- `\yl` copies the link as a reference to paste elsewhere: `[[Page]]` for a page or a tag, `((id))` for a block reference or a block's own `id::` value.
- `\l` opens a menu of what can be done with the link: open it, list its references, show its hover and hierarchy, rename the page, copy its reference, and create the page when it has no file. Each entry shows the key that does it directly.
- The which-key group at `\y` is renamed from `copy block` to `copy`, because `\yl` copies a link, not a block.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for the link under the cursor, new rows in "Default keys in a Logseq graph buffer", and an exception for `ir` and `ar` in "Default keys meet no LazyVim key".

## Impact

- `lua/lsg/link.lua`: new module that finds the link with the server's `textDocument/documentHighlight`, and the text objects, the copy key and the menu.
- `lua/lsg/keys.lua` and `lua/lsg/init.lua`: four new default keys, `ir`, `ar`, `<localleader>yl` and `<localleader>l`.
- `tests/nvim/link.lua`, `tests/nvim/defaults.lua`, `tests/nvim/lazyvim.lua` and `.mise/tasks/lsp/nvim-check`: checks for each key, and for `ir` beside mini.ai.
- `logseq-gardener-docs`: `lsg/How To/Edit a Logseq Graph in Neovim`, the book's link lesson, and a journal entry.
