## Context

codekiln set the book's goal on 2026-12-18 in [Issue #1201 · Open the docs site with the LazyVim Logseq book, and open the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/issues/1201), and wrote there why Logseq is special. [Issue #1191 · Collect codekiln's feedback on the LazyVim Logseq tutorial](https://github.com/codekiln/logseq-gardener/issues/1191) lists the faults the book's text must avoid. [PR #1195 · start the LazyVim Logseq book in the reader's own setup](https://github.com/codekiln/logseq-gardener/pull/1195) rewrites the same landing page and style guide and is still open, so this change starts from its branch. The lessons stay as they are, because [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199) rewrites them.

## Goals / Non-Goals

**Goals:**

- A reader who opens the docs site finds the book first.
- A reader who opens the book learns, in a few short sections, why they'd keep a garden in Logseq's format and tend it in Neovim, in codekiln's words and examples.
- The style guide states the book's goal and audience, so later lessons start from them.

**Non-Goals:**

- Changing any lesson, its title or its steps: [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199) rewrites the lessons.
- Renaming pages: [PR #1170 · plan hyphenated docs page names by 2026-12-20](https://github.com/codekiln/logseq-gardener/pull/1170) plans the renames.
- A `docs:check` rule for the opening's prose: a reviewer checks what it says. The example pages do get a check that they link the book.

## Decisions

- **The home page keeps the command line, after the book.** The site documents both the plugin and the command. The opening paragraph names both, the first section is the book, and the command-line paragraph follows. Moving the command line to its own page was the alternative; it would break "Follow Links Between Pages", which starts at `lsg.md`'s `Get started` section.
- **One short section per question codekiln asked.** "Why Logseq", "Why You'd Care" and "Why Neovim" mirror codekiln's list, so a reader who wants one answer finds it by heading. A single essay was the alternative; headings serve a reader who skims.
- **codekiln's Foods example becomes real pages of the docs graph.** On 2026-12-18 codekiln asked for real pages in the examples. The change adds `Foods/Fruits`, `Foods/Fruits/Apple`, `Foods/Fruits/Banana` and `Foods/Fruits/Cherry`, and the book links every mention of them, so `gd` and `K` work and the folder listing shows files that exist. The book quotes `Foods/Fruits/Apple`, whose blocks nest, as its nested-block example, so one page shows both kinds of hierarchy. Each example page's first block says it is an example for the book and links back to it.
- **The example pages sit outside the `lsg` namespace, so the kind-tag check and the site's includes change.** The docs graph requires every page to be `lsg/…` with a Diataxis kind tag, and `docs:site` publishes only `lsg` and `Diataxis`. Keeping codekiln's names means exempting the example pages from the kind-tag check and checking instead that each links the book. The exemption keys on the tag `[[lsg/Example]]`, not on the name `Foods`, so a later example in another namespace needs no new rule, and the page `lsg/Example` lists every example. `docs:site` adds `--include Foods`. It can't publish by the tag, because `lsg publish` selects pages only by namespace (`--include`, `--exclude`, `--include-all`). Until `lsg publish` can select pages by tag, each new example namespace needs its own `--include` in `docs:site`. [Issue #1211 · Select pages to publish by tag with lsg publish](https://github.com/codekiln/logseq-gardener/issues/1211) adds that option, and then `docs:site` can publish every page tagged `[[lsg/Example]]` with one flag. Renaming the pages to `lsg/Example/Foods/…` was the alternative: it needs no rule change, but the names stop being codekiln's and the sort-order point gets buried under a long prefix. On the built site, the `Foods` pages appear in All pages, as in Logseq, and nowhere else in the navigation, so they don't clutter it.
- **When Neovim shows embeds, the quoted Apple page becomes an embed.** [Issue #1205 · Show a page embed's blocks in place in LazyVim, as Logseq does (prototypes first)](https://github.com/codekiln/logseq-gardener/issues/1205) tracks showing embeds in Neovim.
- **A new `lsg/Namespace` term page**, because the book's term-page rule asks for a page for each Logseq term the book uses, and namespace had none.
- **"Why Neovim" links a language server term page and doesn't name the program.** On 2026-12-18 codekiln said a passing mention helps a reader tell a language server from a plugin, and left the place open. A term page, `lsg/Language-Server`, explains the difference, "Why Neovim" links it once, and lesson 01, where the reader runs `:Lsg status`, carries the passing mention (that lesson changes in [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199)). Naming `lsg lsp` in the opening was the alternative; the book's rule names the server only where the reader acts on it.
- **The practice-copy note moves to "Start Here",** and the credit to Dusty Phillips's book moves to the end, so the reasons come first.

## Risks / Trade-offs

- [The opening speaks in codekiln's first person, drafted by an agent] → codekiln reviews the draft pull request before it merges, as [Issue #1201 · Open the docs site with the LazyVim Logseq book, and open the book with why Logseq and Neovim](https://github.com/codekiln/logseq-gardener/issues/1201) asks.
- [[PR #1195 · start the LazyVim Logseq book in the reader's own setup](https://github.com/codekiln/logseq-gardener/pull/1195) or [PR #1170 · plan hyphenated docs page names by 2026-12-20](https://github.com/codekiln/logseq-gardener/pull/1170) changes the same lines] → rebase onto them before merge; the draft stays a draft until then.
