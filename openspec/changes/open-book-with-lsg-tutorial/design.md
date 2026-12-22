## Context

The LazyVim Logseq book is a set of pages in `logseq-gardener-docs/`, the documentation graph. lazy.nvim installs the plugin by cloning the whole repository, so every reader who installed the plugin has that graph at the plugin's release, as codekiln noted on [Issue #1197 · Take the lsg tutorial inside Neovim with :Tutor lsg](https://github.com/codekiln/logseq-gardener/issues/1197) on 2026-12-18. The lessons send the reader there with commands such as `:vsplit ~/.local/share/nvim/lazy/logseq-gardener/logseq-gardener-docs/pages/lsg___Tutorial___…___05-Capture-and-Nest-a-Thought.md`, which a reader has to copy by hand and which breaks when Neovim's data folder lives elsewhere.

Opening that clone has a cost. lazy.nvim refuses to update a plugin whose checkout has local changes: its status task lists each changed tracked file and says "You have local changes in … Please remove them to update" ([lazy.nvim `manage/task/git.lua`, `M.status`](https://github.com/folke/lazy.nvim/blob/main/lua/lazy/manage/task/git.lua)). The lessons ask the reader to do things that write to a page: `za` on a collapsed answer writes `collapsed::` ([Fold keys write the fold to the page](../../specs/neovim-plugin/spec.md)), and reviewing the book's flashcards with `\f` writes `card-*` lines ([Issue #1532 · Review the LazyVim Logseq book's flashcards in Neovim without changing the plugin's copy](https://github.com/codekiln/logseq-gardener/issues/1532)).

The options weighed:

| Option | Folds and flashcards | Lessons match the installed plugin | Reader's changes survive an update |
|---|---|---|---|
| Open the clone, read-only | blocked | yes | nothing to keep |
| Copy once, never refresh | work | no, the copy ages | yes |
| Copy, replace on each release | work | yes | no: card schedules reset with every release |
| Copy, three-way merge on each release | work | yes | yes, except where a release rewrites the same lines |
| Keep the reader's writes in a separate store, as #1532's first idea | work | yes | yes |

The separate store would mean teaching `lsg lsp` to read and write card schedules and folds somewhere other than the page, for one graph only. The merge gets the same result in Lua, with Git, which every lazy.nvim user has.

## Goals / Non-Goals

**Goals:**

- One command opens the book, or a lesson by number, from any buffer, with no path to type.
- The reader can fold, review flashcards and take notes in the book, and `:Lazy update` keeps working.
- After an update, the book the reader opens matches the plugin they run, and keeps their card schedules and folds.

**Non-Goals:**

- A `:Tutor lsg` file generated from the lessons, as #1197 proposes.
- `:help lsg`, a help file that lists the commands and keymaps, also from #1197.
- Using the copy as the practice graph that lesson 05 offers to readers with no graph of their own.

## Decisions

### One entry point: `:Lsg tutorial`, and no `:Tutor lsg`

`:Lsg tutorial` is the only way into the book from Neovim. A `.tutor` file opens in Neovim's `tutor` filetype, outside any Logseq graph, so `gd`, `K`, `gr` and `\h`, the keymaps the Navigate lessons practise, would do nothing there. The lesson pages opened by `:Lsg tutorial` are the real thing, with the plugin running. codekiln also asked that the book's text live only in the docs graph ("I want to minimize the amount of public text about this project that's not stored in the docs site", on #1197), and a page is that text with no generator in between. The remaining half of #1197, `:help lsg`, is still worth doing, and its help page should point to `:Lsg tutorial`. This change comments on #1197 to narrow it to that.

The name follows Neovim's own `:Tutor`, which is the mnemonic: Neovim's tutorial is `:Tutor`, `lsg`'s is `:Lsg tutorial`. The command gets no keymap. A `<localleader>` keymap exists only in a Logseq graph buffer, and the reader runs this command from wherever they are, a few times in all; Neovim's `:Tutor` has no keymap either.

### Open a copy in Neovim's data folder

`:Lsg tutorial` copies the plugin's `logseq-gardener-docs/` to `stdpath("data")/lsg/docs` and opens pages there. It finds the plugin's folder from the path of its own Lua file, so it works with lazy.nvim, `vim.pack` or any other plugin manager. The copy holds `logseq/config.edn`, so `lsg lsp` attaches to it as to any graph, and `:Lsg status` names the copy's folder.

### Keep the copy current with a three-way merge

Beside the copy, `stdpath("data")/lsg/docs-release` holds the files as the plugin last shipped them. Each `:Lsg tutorial` compares the plugin's files with that folder, and for each file that changed:

- a file the reader left unchanged, or never had, takes the new release's text;
- a file the reader changed is merged with `git merge-file --theirs`, the reader's file as ours, the last release as base and the new release as theirs, so the reader's lines stay and the release wins where both changed the same lines;
- a file the release removed goes from the copy when the reader left it unchanged, and stays when they changed it.

Then the release folder takes the new files. The first run copies everything. A file missing from the copy comes back from the release. A file the reader made before a release shipped one with the same name, such as today's journal, keeps the reader's text, since there is no earlier release to merge from. A file with unsaved changes in a buffer waits for the next run. When nothing changed, the command only opens the page. A file whose merge fails, such as an image, takes the release's version.

### Arguments and splits

`:Lsg tutorial` opens the book's front page, whose lesson list links each lesson. `:Lsg tutorial 05` opens the lesson whose file name has `___05-`, and the command line completes the numbers of the lessons the plugin ships, even before the first copy. A modifier that places a window, such as `:vertical`, `:horizontal` or `:tab`, opens the page in a new window, as with `:help`; any other modifier, such as `:silent`, applies to `:edit`: `:vertical Lsg tutorial 05` opens lesson 05 on the right, which the Write lessons ask for. Without one, the page replaces the current buffer, as `:edit` does.

### #1532

This change makes the book's flashcards safe to review in Neovim, and closes [Issue #1532 · Review the LazyVim Logseq book's flashcards in Neovim without changing the plugin's copy](https://github.com/codekiln/logseq-gardener/issues/1532). Lesson 09, from [PR #1535 · add lesson 09 of the LazyVim Logseq book](https://github.com/codekiln/logseq-gardener/pull/1535), turns its **Not yet:** paragraph into a step that reviews the book's deck with `\f` in the lesson window. #1532 asked for the check in `mise run nvim:first-session`; it lives in `tests/nvim/tutorial.lua` instead, beside the other checks of `:Lsg tutorial`. That test scores a card of the book's deck and checks that the plugin's folder holds no new `card-` line, which needs no Git checkout and runs in `mise run lsp:nvim-check`.

## Risks / Trade-offs

- [A release rewrites a block whose card schedule the reader changed] → `--theirs` keeps the release's lines there, so that card's schedule restarts. Card schedules are property lines under a block, and a release rarely rewrites the same lines.
- [The copy doubles the docs graph on disk] → The docs graph is about 2 MB.
- [`git` is not on `PATH`] → lazy.nvim cannot install the plugin without Git; with another plugin manager, a file the reader changed takes the release's text, and the command says so.
- [The copy runs a second `lsg lsp`] → The client starts only when a book page opens, as for any graph.
