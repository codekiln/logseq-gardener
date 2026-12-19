## Context

The book [LazyVim Logseq for Ambitious Developers](https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/) asks every reader to build a second LazyVim and clone a practice copy of the documentation graph before the second lesson, even a reader like codekiln who already has the plugin in their everyday LazyVim and a graph of their own. Lessons 02 and 03 then assume the practice graph: an empty journal for today and a clean `git status`. "Follow Links Between Pages", the lesson the book points to next, makes one more copy, a `git worktree` at `../lsg-practice`.

codekiln's LazyVim already installs `lsg`'s plugin with the same spec the lesson gives (`{ "codekiln/logseq-gardener", version = "*", opts = {} }` in their dotfiles), with LazyVim's default interface: Noice and Snacks' notifier.

The published site renders a block with `collapsed:: true` and children as a closed `<details>` disclosure (capability `authored-outline-collapse`), and Logseq shows the same block folded.

## Goals / Non-Goals

**Goals:**

- Each Neovim tutorial's main path works in the LazyVim the reader uses every day and in the reader's own graph, the setup codekiln uses.
- A reader who wants a practice copy still finds the whole walkthrough, its reason and its cleanup, one click away.
- A check keeps future lessons from putting the practice copy back in the main path.

**Non-Goals:**

- A guided skill that runs the lessons from a second tmux pane; the book plan lists it as a later chapter.
- A change to how `:Lsg status` shows the graph's path; a separate issue proposes it.

## Decisions

**Lessons 02 and 03 run in the reader's own graph and say what to do when today's journal already has blocks.** Lesson 02 opens today's journal with `\jj`; in a graph where today's journal already has bullets, the reader goes to the last block with `G` and starts a new one with `o`. Lesson 03 links a page the reader knows exists, and names `lsg/How To/Install with mise` as the example for the practice graph. Its `git status` step says the two new files appear among any other changes. The alternative, keeping the documentation graph as the main path for every reader, is what codekiln rejected.

**Lesson 01 drops the second LazyVim and keeps a practice copy of the documentation graph in a collapsed section at its end.** codekiln asked for a reason to set up a second LazyVim, or for the book to drop it. A reader takes the plugin out of an everyday LazyVim by deleting one file and running `:Lazy clean`, so a second LazyVim protected little, and it cost a clone, an `export` in every terminal and a long cleanup. A practice copy of the documentation graph still serves a reader with no graph, or one who would rather keep lesson blocks out of their own, and it costs one `git clone`. Lesson 01 ends with the collapsed section "Practice in a copy of this documentation graph"; lessons 02 and 03 add a collapsed or one-line note where the practice graph differs. A separate page for the practice path would break the existing link to lesson 01; [Issue #1174 · Start the LazyVim Logseq tutorial in the reader's existing setup](https://github.com/codekiln/logseq-gardener/issues/1174) asks to keep the original chapter URL.

**Recall answers hide under their questions.** Each question is its own block with one collapsed `Answer` child, so the reader opens one answer at a time. The check in `docs.py` enforces the shape.

**Each key says where it comes from, in parentheses after its first use in a lesson.** The labels are Vim, Neovim, LazyVim (with the plugin, such as snacks.nvim or Noice, when one provides it), lazy.nvim and logseq-gardener. Each was checked against LazyVim's source at the pinned commit.

**Terms get their own pages in the `lsg/` explanation namespace**, linked at first use. `lsg/Local-Leader` takes the hyphenated form that #1170 plans for every page; the single-word pages are the same either way.

**`<Space>snl` reads the whole `:Lsg status` message.** In LazyVim at commit `855de22` with Noice, tested in a 100- and a 150-column tmux pane: the notification cuts the path at its width and closes after a few seconds; `<Space>n` lists it, but the list and its preview cut the path as well; `:messages` shows nothing, because Noice routes `vim.notify` around it; `<Space>snl`, Noice's last message, shows the whole message and stays until the cursor moves. `<Space>snh`, Noice's history, also shows it in a split. The lesson gives `<Space>snl`, with the mnemonic **s**earch, **n**oice, **l**ast.

**"Follow Links Between Pages" reads the clone the reader already has.** The lesson only reads pages, so a worktree protects nothing. Its step opens `logseq-gardener-docs` in the reader's clone; for codekiln, the ghq clone.

**`docs.py` checks the collapsed sections, the recall answers and each lesson's "Where you are" block.** For each page titled `lsg/Tutorial/Neovim/…`, the check builds the block tree from tab indentation, marks a block collapsed when one of its property lines is `collapsed:: true`, and reports any line naming `NVIM_APPNAME`, `lsg-lazyvim`, `lsg-practice` or `git worktree` whose block has no collapsed block at or above it. A word list is narrow, but these are the names the practice path uses; a lesson that invents a new name for a copy would pass, and review covers that.

**The rule that lessons start in the reader's own setup lives where every agent that writes the book reads it.** `.rulesync/rules/goals.md` gains the rule under "Start from codekiln's taste", so `rulesync generate` gives it to every harness. The book plan and `book-style.md` state it for readers and writers of the book. The `docs.py` check is the mechanical part.

The Logseq parity rule does not apply: this change decides no page that `lsg` knows, offers, shows or publishes.

## Risks / Trade-offs

- [A reader who wants to try `lsg` without adding it to their everyday LazyVim has no separate path] → Lesson 01's step 2 and the landing page's Clean Up section say that removing the plugin takes deleting one file and running `:Lazy clean`.
- [The first-session check (`mise run nvim:first-session`) plays only the practice path] → An AI agent working on this change played the main path by hand, in a LazyVim profile that already had the plugin, on a fixture graph with today's journal and other pages, and recorded the run in the pull request. In that run, typing `[[` listed words from the page and no page names. Lesson 03's step 1 tells the reader to type the full name when that happens, and [Issue #1194 · `[[` completion lists buffer words and no page names after `\jj` on a small graph](https://github.com/codekiln/logseq-gardener/issues/1194) tracks the fix.
