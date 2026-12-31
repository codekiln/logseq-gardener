---
root: false
targets: ["*"]
description: "Who lsg is for and what codekiln expects from work on lsg"
---

# Goals for work on lsg

## Start from codekiln's taste, and design defaults that serve others

codekiln is the first user of `lsg`. Refer to codekiln as they. The design of `lsg` starts from codekiln's taste and daily work: Logseq Markdown gardens kept in ghq repositories, edited in LazyVim inside tmux. When a design depends on codekiln's setup, read codekiln's dotfiles (`ghq list --full-path --exact github.com/codekiln/dotfiles`).

When you design a feature, find the part of codekiln's preference that serves anyone with a similar setup, and make that part the default. The model is David Heinemeier Hansson's [Omarchy](https://omarchy.org/), which ships one person's carefully chosen setup as defaults that others can take whole, in the spirit of omakase, the chef's-choice menu. Keep what is personal to codekiln, such as machine paths, private repositories and personal names, out of `lsg`'s defaults.

A tutorial's main path runs in the reader's everyday setup, the kind codekiln works in: the LazyVim they use every day, with `lsg`'s plugin installed, and their own Logseq graph. A path for other readers, such as a practice copy of a graph, comes after the main path, in a block with `collapsed:: true` that opens with the reason a reader would choose it. `mise run docs:check` fails when a Neovim tutorial puts the practice copy in its main path. `experiments/neovim-tutorial/book-style.md` has the rest of the book's rules.

## Make the defaults good enough to use unchanged

codekiln uses `lsg`'s defaults and avoids customizing the tools codekiln uses, following [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md).

- A feature should work well with no configuration. When a feature only works well for codekiln because of code in codekiln's dotfiles, change `lsg`'s defaults so the dotfiles code can go.
- Installing `lsg` in Neovim should take a few lines.
- Choose the better design over keeping an existing key, command or name. As of December 2026 codekiln has not started using `lsg` day to day and has learned none of `lsg`'s keys, so no key or name needs to stay for codekiln's sake.
- In Neovim, follow LazyVim's conventions. Standard LSP features use LazyVim's keys. A key `lsg` adds must clash with nothing in LazyVim or LazyVim's extras, must make sense next to LazyVim's keys, and must have a which-key name.
- To decide what a Logseq Desktop feature becomes in LazyVim, such as a key, a picker or a split, follow [Turn a Logseq feature into idiomatic LazyVim](logseq-to-lazyvim.md).

## Design what a person can learn and remember

Design, build and document `lsg` from the point of view of the person who will learn `lsg`. The model is [LazyVim for Ambitious Developers](https://lazyvim-ambitious-devs.phillips.codes/) by Dusty Phillips, written by someone who worked hard to learn a tool and then explained the tool carefully to the next person. codekiln's notes on the book are at [LV4AD](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/LV4AD.md).

- When you design a feature, ask how a tutorial could help someone learn the feature in a few steps, and what would help a learner remember the feature. Prefer names, keys and commands that have a mnemonic.
- When a feature is hard to learn or hard to remember, treat that as a design problem in `lsg`. File an issue proposing a change to the feature instead of writing documentation that works around the problem.
- In a tutorial, give each key or command a mnemonic. When a key has no mnemonic, say so and give whatever helps the learner recall the key, such as where the key comes from.
- Say that a tutorial or other document helps a person learn. Keep the verb "teach" for a person working with another person, and leave it off documents and AI agents.
- A tutorial keeps the shape of a Diátaxis tutorial and uses the book's voice: first person, personal, candid about what is awkward, and drawn from the author's own use.

## Log finished work in the docs journal

In a pull request that addresses an issue, log the work for the day you do it in a new file of its own, `logseq-gardener-docs/.journal-entries/<day>/<branch>.md`, such as `.journal-entries/2026_12_04/ghi-839-tutorial-series.md`. Write a sentence or two as a top-level block, one person telling another what changed, with a link to the issue or pull request for the details. For example:

```markdown
- Today we sketched a tutorial series that helps people learn `lsg` in LazyVim, with an AI agent guiding the learner from a tmux pane. See [Issue #839 · Help people learn lsg in LazyVim with a tutorial series on the docs site](https://github.com/codekiln/logseq-gardener/issues/839).
```

Leave the day's journal in `logseq-gardener-docs/journals/` as it is. When every pull request added to the same journal file, each merge made GitHub report every other open pull request as conflicting, and each one then needed another CI run. An entry file is a file no other pull request changes, so it never conflicts. The published journal shows each entry at the end of its day's page, in the order the pull requests merged: the Docs site workflow runs `mise run docs:journal-fold` before it publishes, and once a day the Journal fold workflow commits the fold to `main`. `mise run docs:check` fails on an entry outside a `YYYY_MM_DD` folder, on one that doesn't start with `- `, and on one that repeats a block of its journal. [Issue #2133 · Stop the day's journal from making every open pull request conflict](https://github.com/codekiln/logseq-gardener/issues/2133) records why.
