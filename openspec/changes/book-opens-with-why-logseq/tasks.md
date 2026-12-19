## 1. Pages

- [x] 1.1 Rewrite the opening of `lsg.md` so it names the plugin and the command, and make the book its first section
- [x] 1.2 Open the book's landing page with "What This Is", "Why Logseq", "Why You'd Care" and "Why Neovim", using codekiln's examples from #1201
- [x] 1.3 Add the term pages `lsg/Namespace` and `lsg/Language-Server`, and link the second from "Why Neovim"
- [x] 1.3a Add the example pages `Foods/Fruits`, `Foods/Fruits/Apple`, `Foods/Fruits/Banana` and `Foods/Fruits/Cherry`, link every mention of them, and quote the Apple page as the nested-block example
- [x] 1.3b Tag the example pages `[[lsg/Example]]`, add the page `lsg/Example`, exempt tagged pages from the kind-tag check, check that each links the book, and publish `Foods` in `docs:site`
- [x] 1.4 Add the book's goal and audience to `experiments/neovim-tutorial/book-style.md`
- [x] 1.5 Add an entry to the 2026-12-18 docs journal

## 2. Checks

- [x] 2.1 Run `mise run docs:check` and `openspec validate book-opens-with-why-logseq --strict`
- [x] 2.1a Build the site and check where the example pages appear; ask `lsg lsp` to complete `[[Foods/Fr`
- [x] 2.2 Run `rumdl check` on the changed Markdown
- [ ] 2.3 codekiln reviews the opening in the draft pull request
- [ ] 2.4 Rebase onto #1195 or `main`, and onto #1170's renames, before merge
