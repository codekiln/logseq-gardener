## 1. Check

- [x] 1.1 Add the collapsed-section and recall-answer checks for `lsg/Tutorial/Neovim/` pages to `scripts/docs.py`, and confirm they fail on today's lessons and name the page and line

## 2. Lessons

- [x] 2.1 Rewrite the landing page to lead with the reader's own setup, and collapse the clean-up section
- [x] 2.2 Rewrite lesson 01: main path in the everyday LazyVim and own graph, step headings that say what the reader does, `<Space>snl` for the whole `:Lsg status` message, and the collapsed practice-graph section that gives its reason first
- [x] 2.3 Adjust lessons 02 and 03 for a graph that already has today's journal, other pages and uncommitted changes, with one line for practice-copy readers where steps differ
- [x] 2.4 Make "Follow Links Between Pages" read the reader's existing clone, without a worktree
- [x] 2.5 Update the `lsg` home page's line about the book
- [x] 2.6 Apply codekiln's book-wide notes from #1191: paired collapsed answers, goals that name what the reader gains, source labels, keymap/block/save wording, no Vim-key explanations, term pages, and a `<Space>sk` step in lesson 02

## 3. Audience rule

- [x] 3.1 Record the rule that lessons start in the reader's own setup in the book plan, `experiments/neovim-tutorial/book-style.md` and `.rulesync/rules/goals.md`, then run `rulesync generate`

## 4. Verify

- [x] 4.1 Run `python3 scripts/docs.py` and `mise run docs:check`
- [x] 4.2 Play the main path in a LazyVim profile that already has the plugin, on a fixture graph with today's journal and other pages; play the practice path with `mise run nvim:first-session`
- [x] 4.3 Publish the docs graph and check in a browser that the optional sections start closed
- [x] 4.4 File an `lsg` issue for showing the whole `:Lsg status` path, and link it in #1191
- [x] 4.5 Add today's docs journal entry
