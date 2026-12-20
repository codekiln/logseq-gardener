## 1. Start from the merged book

- [ ] 1.1 Wait for [PR #1195](https://github.com/codekiln/logseq-gardener/pull/1195) and [PR #1202](https://github.com/codekiln/logseq-gardener/pull/1202) to merge and for [PR #1170](https://github.com/codekiln/logseq-gardener/pull/1170)'s renames to land, then rebase this branch onto `main`
- [ ] 1.2 Reread every book page on `main` against the design's comment table, and add any comment codekiln made since 2026-12-19 to the table and the ledger

## 2. Plan page, ledger and style rules

- [ ] 2.1 Rewrite [lsg/LazyVim-Logseq-Book-Plan](https://codekiln.github.io/logseq-gardener/lsg/LazyVim-Logseq-Book-Plan/) with the two parts and the table of what each lesson owns, and a section listing what is outside the book, with reasons and issues
- [ ] 2.2 Add the feedback ledger to the plan page: every comment from the design's table, with its link and the lesson or rule that answers it
- [ ] 2.3 Add to `experiments/neovim-tutorial/book-style.md`: pages as links, cited editor claims, exact targets, detours that come back, lesson-to-lesson continuity, and the list of rejected phrases with rewrite rules
- [ ] 2.4 Teach the `codekiln-review` skill's RuleSync source to read the ledger, and run `rulesync generate`

## 3. Checks

- [ ] 3.1 `scripts/docs.py`: fail a book page that puts a page name of the graph in backticks outside a code block or typed example
- [ ] 3.2 `scripts/docs.py`: read the default `keys`, the fold keys and the `:Lsg` subcommands, and fail when one is owned by no lesson and not listed as outside the book, or by two lessons
- [ ] 3.3 `scripts/docs.py`: fail a book page that contains a rejected phrase, naming the rewrite rule
- [ ] 3.4 Add a failing fixture for each check and confirm each check names the page and line

## 4. Lessons 01 to 06

- [ ] 4.1 Landing page: list the lessons by part, say which reading layout each part uses, and keep #1202's opening
- [ ] 4.2 Lesson 01: install, `:Lsg status`, and opening lesson 02 in the plugin's copy of the docs graph; move the practice copy out
- [ ] 4.3 Lesson 02 from Follow Links Between Pages: real links in the lesson page, cited `K`, "there and back" through `see-also::`, ending on `gd` to lesson 03; delete the old page and make its name an alias of lesson 02
- [ ] 4.4 Check that `lsg publish` keeps the old Follow Links URL working through the alias; if not, file an `lsg` issue and list the changed URL in the pull request
- [ ] 4.5 Lessons 03 and 04 (See What Links Here; Find a Page, a Keymap and a Fold) on existing docs pages, including the `Foods/Fruits` examples
- [ ] 4.6 Lesson 05 (Capture and Nest a Thought) in the reader's garden, with the optional practice copy, and the indent rule linked to [lsg/Logseq-Markdown](https://codekiln.github.io/logseq-gardener/lsg/Logseq-Markdown/)
- [ ] 4.7 Lesson 06 (Link the Things You Keep): a project and a person in place of "Weekend Plan", namespace completion part by part, and the #1194 note on what the menu may show

## 5. Rehearsal and review

- [ ] 5.1 Rewrite `mise run nvim:first-session` to run lessons 01 to 06 in order in one session, and make it pass
- [ ] 5.2 Run `mise run docs:check`, `mise run docs:site` and `rumdl check` on the changed files
- [ ] 5.3 Check every ledger entry against the new text and record the result in the pull request
- [ ] 5.4 Tick the answered notes in [#1191](https://github.com/codekiln/logseq-gardener/issues/1191) with a link to the pull request, and add a docs journal entry

## 6. Later lessons

- [ ] 6.1 File one sub-issue under [#839](https://github.com/codekiln/logseq-gardener/issues/839) each for lessons 07 (Tag and Reference Blocks), 08 (Track Tasks) and 09 (Tend the Garden), each linking this change and its row on the plan page
