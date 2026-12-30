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

In a pull request that addresses an issue, add an entry to the journal of the day you do the work in `logseq-gardener-docs/journals/`, named like `2026_12_04.md`. Write a sentence or two, one person telling another what changed, with a link to the issue or pull request for the details. For example:

```markdown
- Today we sketched a tutorial series that helps people learn `lsg` in LazyVim, with an AI agent guiding the learner from a tmux pane. See [Issue #839 · Help people learn lsg in LazyVim with a tutorial series on the docs site](https://github.com/codekiln/logseq-gardener/issues/839).
```

Add the entry as a new top-level block at the end of the journal, and leave the other entries as they are. Git merges a journal by keeping the lines from both sides, so when your branch and main both change the same entry, the journal ends up with both versions of it. GitHub still reports a conflict when two branches add to the same journal, so after a merge into main, the Journal conflicts workflow (`.github/workflows/journal-conflicts.yml`) may merge main into your branch and push. It waits until your branch's checks finish, so the push never cancels them. Pull before you push to your branch again.
