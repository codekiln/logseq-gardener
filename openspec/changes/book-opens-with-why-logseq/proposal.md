## Why

A reader who opens the docs site sees a command-line tool first, and the LazyVim Logseq book is one line under "Look something up". The book itself starts with how to read the lessons, never saying why a Vim user would keep a garden in Logseq's format. On 2026-12-18 codekiln set the book's goal: help someone who knows Vim learn knowledge gardening in Logseq's format, with logseq-gardener's keymaps as the means. codekiln asked for the book to be front and center on the site, and to open with what logseq-gardener is, why Logseq is special, why the reader should care and why Neovim makes it possible, built from codekiln's own words ([Issue #1201 · Open the docs site with the LazyVim Logseq book, and open the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/issues/1201)). A reader who has those reasons first can see what each lesson's practice is for.

## What Changes

- The docs home page, `lsg`, opens by saying `lsg` helps you keep a knowledge garden in Logseq's format, as a Neovim plugin and a command-line tool, and its first section links the book. The "Get started" section, which "Follow Links Between Pages" uses, stays.
- The book's landing page opens with what logseq-gardener is and who the book is for, then sections "Why Logseq", "Why You'd Care" and "Why Neovim". They keep codekiln's examples: `[[Foods/Fruits/Apple]]` beside `[[Foods/Fruits/Banana]]` on disk, nested blocks, and Markdown that reads well as text. Each term links its page.
- New term pages `lsg/Namespace` and `lsg/Language-Server`. The second says how the plugin, Lua code in Neovim, differs from `lsg lsp`, the program that reads the graph and answers Neovim's requests; "Why Neovim" links it without naming the program.
- Example pages `Foods/Fruits`, `Foods/Fruits/Apple`, `Foods/Fruits/Banana` and `Foods/Fruits/Cherry` join the docs graph, so every mention of codekiln's example is a real link. Each carries `tags:: [[lsg/Example]]`; `mise run docs:check` exempts pages with that tag from the kind-tag rule and checks that each links the book, a new page `lsg/Example` lists them, and `mise run docs:site` publishes the `Foods` namespace.
- The style guide `experiments/neovim-tutorial/book-style.md` records the book's goal and audience.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `docs-graph`: the home page leads with the book; the book's landing page opens with why Logseq and Neovim; the book's example pages, tagged `[[lsg/Example]]`, are exempt from the kind-tag rule and must link the book.
- `docs-site`: `mise run docs:site` also publishes the `Foods` namespace.

## Impact

`logseq-gardener-docs/pages/lsg.md`, the book's landing page, new pages `lsg/Namespace`, `lsg/Language-Server` and `Foods/Fruits/…`, `scripts/docs.py`, `.mise/tasks/docs/site`, the 2026-12-18 docs journal and `experiments/neovim-tutorial/book-style.md`. No change to `lsg` or its Neovim plugin. The change builds on [PR #1195 · start the LazyVim Logseq book in the reader's own setup](https://github.com/codekiln/logseq-gardener/pull/1195) and rebases onto the page renames of [PR #1170 · plan hyphenated docs page names by 2026-12-20](https://github.com/codekiln/logseq-gardener/pull/1170) before it merges.
