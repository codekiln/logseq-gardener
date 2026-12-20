## Why

[LazyVim Logseq for Ambitious Developers](https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Neovim/LazyVim-Logseq-for-Ambitious-Developers/) is meant to help a person who knows Vim learn knowledge gardening in Logseq's format, with `lsg` in LazyVim as the means. Today it reads as pages written one at a time, not as one book.

codekiln read it on 2026-12-18 and 2026-12-19 and found the same kinds of problem again and again:

- The book gives the same instructions twice. [Follow Links Between Pages](https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Neovim/Follow%20Links%20Between%20Pages/) repeats lesson 01's setup and lesson 03's `K`, `gd` and `Ctrl-o` steps. codekiln: "it's weird that we're offering the same instructions twice."
- Lessons name pages in backticks, such as `` `Get started` `` and `` `lsg.md` ``, where a Logseq reader expects a link they can follow. codekiln: "the tutorial needs to lean into logseq more, not describe it with backticks."
- Lessons make claims about Vim without a source, refer to "the same link" or "the nested block" without saying which, and send the reader to a page without bringing them back.
- Lesson 03 says the `[[` menu shows nothing after `[[Weekend Plan`. In codekiln's LazyVim the menu listed words from the buffer, which is bug [#1194](https://github.com/codekiln/logseq-gardener/issues/1194). The text and the real behavior disagree.
- The navigation lessons depend on a page that an earlier step had the reader make up, and the book has three lessons while the plugin has many more keymaps. codekiln: "where's the rest of the tutorial?"

Fixing each sentence where codekiln pointed has not worked: [#1191](https://github.com/codekiln/logseq-gardener/issues/1191) collects more than two dozen notes, and new pages repeat the old problems. codekiln asked for a redesign "so nothing is out of place": "the whole book / tutorial needs to be imbued with a sense of continuity and integrity and design."

The choices were to keep patching lessons, to merge the standalone tutorial into the book as one more lesson, or to plan the whole book once: its arc, what each lesson owns, and rules that every lesson follows and that `mise run docs:check` enforces. Only the last stops the same problems from coming back as the book grows, so this change plans the whole book. Rewriting the lesson pages follows from the approved design.

## What Changes

- The book has two parts, as codekiln set out in [#1197](https://github.com/codekiln/logseq-gardener/issues/1197#issuecomment-7856822805) and [#1199](https://github.com/codekiln/logseq-gardener/issues/1199): **Navigate**, where the reader moves around the lesson pages themselves in the docs graph and changes no file, then **Write**, where the reader writes in their own garden. Every lesson planned for the book has a place in one part.
- Each concept, keymap and setup step belongs to exactly one lesson. Later lessons use it by name, with a link to the lesson that owns it. The book plan page lists what each lesson owns.
- [Follow Links Between Pages](https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Neovim/Follow%20Links%20Between%20Pages/) stops being a separate tutorial. Its steps on real links become the first Navigate lesson, its setup steps go, and the old page name becomes an alias of that lesson.
- New book-wide rules: a page of the graph is written as a `[[link]]`; every claim about how Vim, Neovim or LazyVim behaves links its documentation; every step names its target by the exact text the cursor goes on; a step that sends the reader to another page brings them back; each lesson starts where the previous one ended and ends by opening the next; and the text matches what the reader will see, or says where it may differ and links the issue.
- `mise run docs:check` gains checks for page names in backticks and for keymaps that no lesson owns or that two lessons own. `mise run nvim:first-session` runs the lessons in order in one session, so a lesson that does not start where the previous one ended fails it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `docs-graph`: adds requirements for how the LazyVim Logseq book is structured and checked: lesson ownership, links instead of code-formatted page names, cited claims about editor behavior, continuity between lessons, and keymap coverage.
- `docs-site`: `mise run docs:site` passes `--redirect-old-urls`, so the renumbered lessons' old URLs open the lessons that replaced them.

## Impact

- `logseq-gardener-docs/pages/`: the book's landing page, the book plan page, every lesson page, and [Follow Links Between Pages](https://codekiln.github.io/logseq-gardener/lsg/Tutorial/Neovim/Follow%20Links%20Between%20Pages/). New lesson pages for the planned lessons.
- `experiments/neovim-tutorial/book-style.md`: the new rules.
- `scripts/docs.py`: the new checks.
- `mise run nvim:first-session`: rehearses the new lessons in their new order.
- Builds on [PR #1195 · start the LazyVim Logseq book in the reader's own setup](https://github.com/codekiln/logseq-gardener/pull/1195) and [PR #1202 · open the docs site with the book, and the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/pull/1202), and on the page renames that [PR #1170 · plan hyphenated docs page names](https://github.com/codekiln/logseq-gardener/pull/1170) lands on 2026-12-20.

## Citations

- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [My/Principle/Dispel Ambiguity](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Dispel%20Ambiguity.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
- [My/Pref/Writing/Be specific and explicit](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Writing___Be%20specific%20and%20explicit.md)
- [My/Pref/Writing/Give every sentence a subject that can do its verb](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Writing___Give%20every%20sentence%20a%20subject%20that%20can%20do%20its%20verb.md)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
