## Context

[#1201](https://github.com/codekiln/logseq-gardener/issues/1201) records codekiln's direction from 2026-12-18 and codekiln's own account of why Logseq is special. [#1191](https://github.com/codekiln/logseq-gardener/issues/1191) lists the faults to avoid in the book's prose. [PR #1195](https://github.com/codekiln/logseq-gardener/pull/1195), still open, reworks the same landing page and the style guide, so this change builds on its branch. [#1199](https://github.com/codekiln/logseq-gardener/issues/1199) owns the lessons' restructure; this change leaves lesson content alone.

## Goals / Non-Goals

**Goals:**

- A reader who opens the docs site finds the book first.
- A reader who opens the book learns, in a few short sections, why they'd keep a garden in Logseq's format and tend it in Neovim, in codekiln's words and examples.
- The style guide states the book's goal and audience, so later lessons start from them.

**Non-Goals:**

- Changing any lesson, its title or its steps (#1199).
- Renaming pages (#1170).
- A `docs:check` rule for the opening: the requirement is about what the prose says, and a reviewer checks it.

## Decisions

- **The home page keeps the command line, after the book.** The site documents both the plugin and the command. The opening paragraph names both, the first section is the book, and the command-line paragraph follows. Moving the command line to its own page was the alternative; it would break "Follow Links Between Pages", which starts at `lsg.md`'s `Get started` section.
- **One short section per question codekiln asked.** "Why Logseq", "Why You'd Care" and "Why Neovim" mirror codekiln's list, so a reader who wants one answer finds it by heading. A single essay was the alternative; headings serve a reader who skims.
- **Show real pages of the docs graph beside codekiln's example.** codekiln asked on 2026-12-18 for a real page: an embed would be most idiomatic, and quoted text is fine until Neovim shows embeds ([#1205](https://github.com/codekiln/logseq-gardener/issues/1205)). The sort-order point keeps `Foods/Fruits/Apple` and `Banana`, codekiln's own example, then lists neighbouring `lsg/How To/…` files. The nested-block example quotes the start of lesson 02, "Capture and Nest a Thought", without its prerequisites and step instructions, and links the page. Its sections nest plainly, and its text is about keeping notes. An invented Apple page was the first draft, and a release-key how-to the second; codekiln preferred a real page about keeping notes, which a reader of the book would keep in their own garden. Lesson 02's text can change in #1199's restructure, so the quote is checked again at rebase.
- **A new `lsg/Namespace` term page**, because the book's term-page rule asks for a page for each Logseq term the book uses, and namespace had none.
- **"Why Neovim" links a language server term page and doesn't name the program.** On 2026-12-18 codekiln said a passing mention helps a reader tell a language server from a plugin, and left the place open. The managing session decided: a term page, `lsg/Language-Server`, explains the difference, "Why Neovim" links it once, and lesson 01, where the reader runs `:Lsg status`, carries the passing mention (that lesson belongs to #1199's worker). Naming `lsg lsp` in the opening was the alternative; the book's rule names the server only where the reader acts on it.
- **The practice-copy note moves to "Start Here",** and the credit to Dusty Phillips's book moves to the end, so the reasons come first.

## Risks / Trade-offs

- [The opening speaks in codekiln's first person, drafted by an agent] → codekiln reviews the draft pull request before it merges, as #1201 asks.
- [#1195 or #1170 changes the same lines] → rebase onto them before merge; the draft stays a draft until then.
