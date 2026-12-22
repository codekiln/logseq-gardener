## 1. Plan ([PR #1271](https://github.com/codekiln/logseq-gardener/pull/1271))

- [x] 1.1 Merge `main`, which holds [PR #1195](https://github.com/codekiln/logseq-gardener/pull/1195) and [PR #1202](https://github.com/codekiln/logseq-gardener/pull/1202), into this branch
- [x] 1.2 Reread every book page on `main` against the design's comment table, and add any comment codekiln made since 2026-12-19 to the table (none since the table was written)
- [x] 1.3 Split the work into one pull request per step (design Decision 11)

## 2. Plan page, ledger, style rules and checks

- [x] 2.1 Rewrite [lsg/LazyVim-Logseq-Book-Plan](https://codekiln.github.io/logseq-gardener/lsg/LazyVim-Logseq-Book-Plan/) with the two parts, the table of what each lesson owns, and a section listing what is outside the book, with reasons and issues
- [x] 2.2 Add the feedback ledger to the plan page: every comment from the design's table, with its link and the lesson or rule that answers it
- [x] 2.3 Add to `experiments/neovim-tutorial/book-style.md`: pages as links, cited editor claims, exact targets, detours that come back, lesson-to-lesson continuity, and the list of rejected phrases with rewrite rules
- [x] 2.4 Point the book section of `.rulesync/rules/priorities.md` at the ledger, and run `rulesync generate`
- [x] 2.5 `scripts/docs.py`: fail a book page that puts a page name of the graph in backticks outside a code block or typed example
- [x] 2.6 `scripts/docs.py`: read the default `keys`, the fold keys and the `:Lsg` subcommands, and fail when one is owned by no lesson and not listed as outside the book, or by two lessons
- [x] 2.7 `scripts/docs.py`: fail a book page that contains a rejected phrase, naming the rewrite rule
- [x] 2.8 Add a failing fixture for each check and confirm each check names the page and line
- [x] 2.9 Landing page: list the lessons by part, mark each unwritten lesson "planned", say which reading layout each part uses, and keep the opening on why Logseq and why Neovim that [PR #1202 · open the docs site with the book, and the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/pull/1202) wrote

## 3. Lesson 02, Follow a Link and Come Back

- [x] 3.1 Lesson 01: install, `:Lsg status`, and a last step that opens lesson 02 in the plugin's copy of the docs graph; move the practice copy out
- [x] 3.2 Renumber lessons 02 and 03 as 05 and 06, keep each old name as an `alias::`, and list the changed URLs in the pull request. In lesson 06, keep each step that presses `K`, `gd`, `Ctrl-o` or `gr`, and replace the sentences that explain `K`, `gd` and `Ctrl-o` with a link to lesson 02. Mark lessons 05 and 06 "being rewritten" on the landing page
- [x] 3.3 Lesson 02 from Follow Links Between Pages: real links in the lesson page, cited `K`, "there and back" through `see-also::`, ending on `gd` to lesson 03; delete the old page and make its name an alias of lesson 02. Until lesson 03 merges, lesson 02 ends on lesson 05, the next written lesson; task 4.1 moves the ending to lesson 03
- [x] 3.4 List the old names of Follow Links Between Pages and of lessons 02 and 03 under `:lsg/redirects` in `logseq-gardener-docs/logseq/config.edn`, add `--redirect-old-urls` to `mise run docs:site`, check in the built site that each old URL opens its new page, and list the changed URLs in the pull request
- [x] 3.5 Rehearse lessons 01 and 02 in order with `mise run nvim:first-session`

## 4. Lessons 03 and 04, one pull request each

- [x] 4.1 Lesson 03, See What Links Here, on existing docs pages, including the `Foods/Fruits` examples, rehearsed after lesson 02, and replace lesson 06's explanation of `gr` with a link to lesson 03
- [x] 4.2 Lesson 04, Find a Page, a Keymap and a Fold, rehearsed after lesson 03, ending with the switch to the Write layout

## 5. Lessons 05 to 10, one pull request each

- [x] 5.1 Lesson 05, Capture and Nest a Thought, in the reader's garden, with the optional practice copy, and the indent rule linked to [lsg/Logseq-Markdown](https://codekiln.github.io/logseq-gardener/lsg/Logseq-Markdown/)
- [x] 5.2 Lesson 06, Link the Things You Keep: a project and a person in place of "Weekend Plan", namespace completion part by part, and a note that the `[[` menu may also list words from open buffers, linking [Issue #1194 · `[[` completion lists buffer words and no page names after \jj on a small graph](https://github.com/codekiln/logseq-gardener/issues/1194)
- [x] 5.3 Lesson 07, Tag and Reference Blocks
- [x] 5.4 Lesson 08, Track Tasks
- [x] 5.5 Lesson 09, Remember What You Learn, with each lesson's recall questions as `#card` blocks ([Issue #1433](https://github.com/codekiln/logseq-gardener/issues/1433))
- [ ] 5.6 Lesson 10, Tend the Garden, with what the plugin can't do yet listed on the plan page with its issue

## 6. In every book pull request

- [ ] 6.1 Run `mise run docs:check`, `mise run docs:site` and `rumdl check` on the changed files
- [ ] 6.2 Check every ledger entry against the new text and record the result in the pull request
- [ ] 6.3 Tick the answered notes in [#1191](https://github.com/codekiln/logseq-gardener/issues/1191) with a link to the pull request, and add a docs journal entry

## 7. Drawings that fit a half-width window

- [x] 7.1 `scripts/docs.py`: fail a drawing line in a book code block wider than 80 columns, counting a tab as 2, and name the page, line and width
- [x] 7.2 Lesson 04: describe the Keymaps picker in sentences in place of its drawing; lesson 01: fit the graph's folder listing
- [x] 7.3 `book-style.md`: the rule that drawings fit a half-width window; the ledger entry for codekiln's "hard to read."
- [x] 7.4 Rehearse each changed lesson in a half-width LazyVim window with `mise run nvim:try`
