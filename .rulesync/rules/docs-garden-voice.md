---
root: false
targets: ["*"]
description: "What codekiln's hand edits to the docs garden ask of every page an agent writes"
---

# Write docs pages the way codekiln edits them

Use this rule when you write or revise a page in `logseq-gardener-docs/`, and in the self-review before you push one. Each lesson comes from passages codekiln rewrote by hand. [Lessons From codekiln's Hand Edits](../../logseq-gardener-docs/pages/lsg___Ref___Hand-Edit-Lessons.md) keeps every before and after pair; each "lesson N" below refers to the numbered lesson on that page. [Communication style](communication-style.md) applies to every page, and the book adds [book-style.md](../../experiments/neovim-tutorial/book-style.md).

## Write in codekiln's voice

- Write How-To and explanation pages in the first person, as codekiln recommending what they use and why. State a habit of codekiln's only when codekiln has written it down; otherwise leave a TODO for codekiln to fill in. Why: codekiln rewrote "mise installs `lsg` from the archives" as "I recommend using mise to install the latest version", and added "Personally, I do both" (lesson 1).
- Hedge a claim about another project that you can't check, and link its source when you can. Why: codekiln rewrote "In their model, the entire graph needed to be processed" as "Logseq/Original seemingly needed the entire graph to be processed" (lesson 10).
- Say how a document was made when it matters to the reader, such as AI help in writing it. Why: codekiln added "(with heavy AI assistance)" to the book's "I wrote it" (lesson 12).

## Put the main path first

- Number only the steps of the main path. Put other ways and optional steps under a later heading, each in a block with `collapsed:: true` when the reader rarely needs it. Why: codekiln cut the install page's numbered steps to install and check, and moved pinning a version, `mise exec` and checksums under "Optional Installation Steps" (lesson 2).
- Put the fix for a step's likely failure inside that step, and repeat there in bold the condition the reader missed. Why: codekiln added the `command not found` help to "Check the install", where the reader first sees the error (lesson 6).
- Open a page that introduces a tool with a question heading, and answer with a short list of what the reader gets, not a dense defining paragraph. Why: codekiln opened `[[lsg]]` with "What is Logseq Gardener?" over a list of the plugin, the command-line tool and the SDK (lesson 5).

## Link a concept instead of explaining it

- When a page leans on a concept or a tool, link the concept's page and explain it there, not inline. If the page doesn't exist, create it at the concept's own name; a short page with a TODO is enough, because a reader can follow a link to a short page but not to a missing one. Add a new top-level name to the `--include` list in `.mise/tasks/docs/site`, or the site won't publish the page. Why: codekiln replaced the book's paragraph on Logseq with one sentence that links `[[Logseq]]`, and started pages such as `[[mise]]` and `[[Obsidian]]` (lesson 3).
- Move a long case for a tool out of a tutorial or a How-To onto an explanation page, and leave one sentence that links it. Why: codekiln moved the book's case for Logseq to `[[Logseq/Awesome]]` (lesson 7).
- Write a tool or concept that has a page as a link, in headings too. Keep code formatting for what the reader types. Why: codekiln rewrote "How To Install with mise" as "How To Install the [[lsg/CLI]] with [[mise]]" (lesson 4).
- Write a key as a code span that links to its page under `lsg/Keymap`, wherever a page names the key. Why: codekiln linked the bare `gd` in the book to its page, and a later pass wrote it as [`gd`]([[lsg/Keymap/gd]]) (lesson 9).

## Explain by what the reader already knows

- Explain a tool to developers by comparing it with a tool they already use. Why: codekiln explained the plugin by calling Logseq's desktop app an IDE and a graph a codebase, and compared `mise.toml` with `package.json` (lesson 8).

## Keep codekiln's words when you revise them

When you revise a passage codekiln wrote, keep their strongest opinions, their own terms and their qualifiers, even when you change the sentence around them. Before you merge, compare your text with codekiln's original diff and put back anything of theirs your pass dropped. Why: an editing pass over codekiln's pages dropped a cloud service "trying to manipulate me", the term "idiomatic" and the "currently" in "not *currently* designed" until a reviewer compared it with codekiln's diff (lesson 13). For the book, [Keep the words codekiln wrote by hand](../../experiments/neovim-tutorial/book-style.md#keep-the-words-codekiln-wrote-by-hand) also limits what you may change.

## Learn from new hand edits

When a pull request carries codekiln's hand edits to prose, or `mise run style:harvest` lists commits on `main` that no lesson covers, load the `harvest-hand-edits` skill and add the lessons before you start other work on the docs. `mise run docs:check` fails on the sentences listed under "Sentences codekiln rewrote" on the lessons page, so a sentence codekiln replaced doesn't come back.
