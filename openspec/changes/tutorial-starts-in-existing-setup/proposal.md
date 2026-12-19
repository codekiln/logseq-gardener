## Why

The LazyVim Logseq book starts every reader in a second LazyVim and a practice copy of the documentation graph. codekiln, the book's first reader, uses LazyVim every day with `lsg`'s plugin already installed, keeps their own Logseq graphs, and is not trying `lsg` out. On 2026-12-18 codekiln said the lessons should start with their own setup and serve other readers second ([#1174](https://github.com/codekiln/logseq-gardener/issues/1174), notes on lesson 01 in [#1191](https://github.com/codekiln/logseq-gardener/issues/1191)).

## What Changes

- Each Neovim tutorial's main path uses the reader's everyday LazyVim, with `lsg`'s plugin installed, and the reader's own Logseq graph. Lesson 02 and lesson 03 give steps that work in a graph that already has today's journal, other pages and other uncommitted changes.
- The second LazyVim (`NVIM_APPNAME`) is dropped: taking the plugin out of an everyday LazyVim is one file and `:Lazy clean`, so a whole copy costs more setup than it saves. A practice copy of the documentation graph stays, in an optional section that starts collapsed, for a reader with no graph or one who would rather keep lesson blocks out of theirs. The section opens with that reason.
- Lesson 01's step to read `:Lsg status` points to `<Space>snl`, the key that shows the whole message again and keeps it on screen.
- "Follow Links Between Pages" reads the documentation graph in the reader's existing clone. Its sibling `git worktree` is gone, because the lesson changes no file.
- `mise run docs:check` fails when the practice copy appears outside a collapsed block in a Neovim tutorial, when a recall answer appears next to its question, or when the tutorial's Steps section opens with anything other than a "Where you are" block.
- Further notes from codekiln in #1191 apply across the book: each recall question gets its own answer, collapsed; learning goals name what the reader gains, without mechanics; every key, command and behaviour says where it comes from; the book says "keymap", "block" and "save"; standard Vim keys are a prerequisite, not explained; terms such as block, graph, journal, keymap and local leader get their own pages; and lesson 02 gains a step on finding keymaps with `<Space>sk`.
- We add the same rule to the book plan, `experiments/neovim-tutorial/book-style.md` and `.rulesync/rules/goals.md`: a lesson's main path runs in the LazyVim the reader uses every day and in the reader's own graph, the setup codekiln uses, and a practice copy for other readers sits in a collapsed section after the main path.

Page names stay as they are; [#1170](https://github.com/codekiln/logseq-gardener/pull/1170) renames the pages separately.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `docs-graph`: new requirements that a Neovim tutorial starts in the reader's own setup with the practice copy in a collapsed block, that each recall answer starts hidden, and that each lesson's Steps section opens with a "Where you are" block, all checked by `mise run docs:check`.

## Impact

Pages under `lsg/Tutorial/Neovim/`, new term pages (`lsg/Block`, `lsg/Graph`, `lsg/Journal`, `lsg/Keymap`, `lsg/Local-Leader`), the book plan in `logseq-gardener-docs/pages/`, the `lsg` home page's line about the book, `scripts/docs.py`, `experiments/neovim-tutorial/book-style.md`, `.rulesync/rules/goals.md` and the files `rulesync generate` writes from it. No change to `lsg` or its Neovim plugin; separate issues propose how `:Lsg status` could show the whole path and how `<Space>sk` could find every logseq-gardener keymap.

## Citations

- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [My/Principle/Simplify/Avoid Cognitive Load](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Avoid%20Cognitive%20Load.md)
- [My/AI/Rule/Suggest-Fixes-That-Reach-Every-Agent](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___Suggest-Fixes-That-Reach-Every-Agent.md)
