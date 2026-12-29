## Why

Logseq 0.10.15 opens on its Journals view, and a person writes the day's notes right there, under today's title, without opening a page ([`journal.cljs`](https://github.com/logseq/logseq/blob/0.10.15/src/main/frontend/components/journal.cljs#L26-L93)). In LazyVim, `\ja` shows the same journals, but read-only: each edit costs a `<CR>` into the journal and a trip back. Editing in place needs one buffer that saves into several files. LazyVim users already know that shape: LazyVim's own search and replace, grug-far.nvim, lets you edit result lines and write them back to their files, and oil.nvim does the same for a folder. A split per journal would keep each file in its own buffer, but splits cannot scroll as one list the way Logseq's view does. The design's Context compares the options. [Issue #1655 · Edit journals in place in the Journals view, as Logseq does](https://github.com/codekiln/logseq-gardener/issues/1655) asks for this.

## What Changes

- The Journals view (`\ja`, `:Lsg journals`) becomes a buffer you edit. `:w` saves each journal whose lines changed to its own file, and creates the file of a journal that had none.
- `lsg lsp` attaches to the view, so completion after `[[`, `#` and `/` works there, and the outline keys work on its blocks.
- Titles and linked references stay as Logseq shows them. When an edit changes one, or a journal changed in another buffer since the view showed it, `:w` writes nothing and says which line or journal to look at.
- `<CR>` and `gd` still open the journal or page at the line.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: a new requirement for the Journals view, which says you can edit each journal in it and save with `:w`.

## Impact

- `lua/lsg/journals.lua`: the view's buffer, its regions, and the write.
- `.mise/tasks/lsp/nvim-check`: the check of the view.
- `logseq-gardener-docs`: the Journals audit page and the feature index, How-To step 12, the `\ja` key page, the Neovim Cheat Sheet, and a journal entry. `doc/lsg.txt` is generated again.

## Citations

- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
