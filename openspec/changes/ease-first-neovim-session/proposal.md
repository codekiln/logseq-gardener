## Why

A first session in LazyVim with `lsg`'s plugin breaks in two places, found while running the first lesson of the Logseq-in-LazyVim tutorial series (issue #839) in a fresh LazyVim profile:

- `\jj` opens today's journal as an empty buffer. The page has no bullet, so Enter, `o` and Tab have no outline to continue, and a learner who types text writes a file that is not an outline. `:Lsg page` already opens a new page with one empty bullet, so a new journal and a page opened by `gd` disagree with it.
- LazyVim's blink.cmp menu offers friendly-snippets' Markdown snippets while a learner types prose. Typing `thought` offers the `strikethrough` snippet, preselected, and Enter inserts `~~~~` instead of starting a new block. In a Logseq graph, Enter at the end of a block is the key that starts the next one.

## What Changes

- A new, empty page or journal buffer in a Logseq graph opens holding one empty bullet, `-`, when it opens through `:Lsg journal`, `:Lsg page` or `gd` on a page link. A journal opened by `gd` on a journal link keeps today's behaviour, because the server may still write a template into it.
- The first character typed after a lone `-` at the end of a line follows a space, so `A` and `a` give `- text`.
- blink.cmp's Snippets source is off in a Logseq graph buffer, unless the option `hide_snippets_source` is `false`, as the Path source already is.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: new requirements for the empty-page bullet, the space after an empty bullet and the Snippets source.

## Impact

`lua/lsg/outline.lua`, `lua/lsg/commands.lua`, `lua/lsg/completion.lua`, `lua/lsg/init.lua`, `lazy.lua` and the headless Neovim checks in `tests/nvim/`. The Neovim guide and cheat sheet say what a new journal holds.
