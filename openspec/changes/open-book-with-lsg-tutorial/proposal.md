## Why

A reader who installs `lsg`'s Neovim plugin already has the LazyVim Logseq book on disk, because lazy.nvim clones the whole repository, docs graph included. Today each lesson tells the reader to type a long path into that clone. Opening the clone also invites changes: a fold, or a flashcard score, writes into a lesson page, and lazy.nvim then refuses to update the plugin. The reader needs one command that opens the book, and lets them fold and review cards without blocking `:Lazy update`. The choices were to open the clone read-only, which blocks the folds and flashcards the lessons use, or to open a copy that the command keeps in step with each release. The design's Context weighs them and the question of a second entry point, `:Tutor lsg`.

## What Changes

- Add `:Lsg tutorial [lesson]`. It copies the plugin's docs graph into Neovim's data folder, brings the copy up to the installed release with a three-way merge that keeps the reader's changes, and opens the book's front page, or the lesson with that number. A command modifier such as `:vertical` opens it in a split.
- The command works in any buffer, inside a Logseq graph or not, and completes the lesson numbers.
- The plugin's own clone is never written to, so `:Lazy update` keeps working after the reader folds a block or reviews a card in the book.
- The book's lessons, the Neovim Cheat Sheet and the Logseq Desktop in Neovim audit replace the long paths with `:Lsg tutorial`.
- `:Tutor lsg` stays unbuilt: `:Lsg tutorial` is the one way into the book from Neovim.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `neovim-plugin`: adds the requirement that `:Lsg tutorial` opens a writable copy of the docs graph and keeps it in step with the installed release.

## Impact

- New module `lua/lsg/tutorial.lua`; `lua/lsg/commands.lua` and `plugin/lsg.lua` gain the subcommand.
- A new headless Neovim test under `tests/nvim/`.
- Book pages in `logseq-gardener-docs/pages/`, the audit page and the cheat sheet.
- Uses `git merge-file`, which every lazy.nvim install already has, since lazy.nvim installs plugins with Git.

## Citations

- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [My/Pref/Dev/Tool/logseq-gardener/Parity-With-Logseq](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Tool___logseq-gardener___Parity-With-Logseq.md)
