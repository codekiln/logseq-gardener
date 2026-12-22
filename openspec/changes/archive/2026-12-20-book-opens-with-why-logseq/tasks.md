## 1. Pages

- [x] 1.1 Rewrite the opening of `lsg.md` so it names the plugin and the command, and make the book its first section
- [x] 1.2 Open the book's landing page with "What This Is", "Why Logseq", "Why You'd Care" and "Why Neovim", using codekiln's examples from [Issue #1201 · Open the docs site with the LazyVim Logseq book, and open the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/issues/1201)
- [x] 1.3 Add the term pages `lsg/Namespace` and `lsg/Language-Server`, and link the second from "Why Neovim"
- [x] 1.3a Add the example pages `Foods/Fruits`, `Foods/Fruits/Apple`, `Foods/Fruits/Banana` and `Foods/Fruits/Cherry`, link every mention of them, and quote the Apple page as the nested-block example
- [x] 1.3b Tag the example pages `[[lsg/Example]]`, add the page `lsg/Example`, exempt tagged pages from the kind-tag check, check that each links the book, and publish `Foods` in `docs:site`
- [x] 1.4 Add the book's goal and audience to `experiments/neovim-tutorial/book-style.md`
- [x] 1.5 Add an entry to the 2026-12-18 docs journal

## 2. Checks

- [x] 2.1 Run `mise run docs:check` and `openspec validate book-opens-with-why-logseq --strict`
- [x] 2.1a Build the site and check where the example pages appear; ask `lsg lsp` to complete `[[Foods/Fr`
- [x] 2.2 Run `rumdl check` on the changed Markdown
- [x] 2.3 codekiln reviews the opening in the draft pull request (codekiln reviewed PR #1202 before it merged)
- [x] 2.4 Rebase onto [PR #1195 · start the LazyVim Logseq book in the reader's own setup](https://github.com/codekiln/logseq-gardener/pull/1195) or `main`, and onto the renames of [PR #1170 · plan hyphenated docs page names by 2026-12-20](https://github.com/codekiln/logseq-gardener/pull/1170), before merge (PR #1202 merged onto `main` after #1195; the page names it uses are on `main`)
