---
name: harvest-hand-edits
description: Turn codekiln's hand edits to the docs garden or the book into lessons, rules and checks, so agents write what codekiln wanted the first time. Use when a pull request carries codekiln's hand edits to prose, when `mise run style:harvest` lists unharvested commits, or when asked to learn from codekiln's edits.
targets: ["agentsskills", "claudecode", "codexcli"]
license: MIT
---

# Harvest hand edits

A passage codekiln rewrote by hand is a correction: the text before is usually an agent's and sometimes codekiln's own earlier draft, and codekiln's text is the after. Find out which with `git log -S'<before text>' origin/main`, and say which in the lesson. This skill turns each correction into a lesson that every agent reads, and into a check where a check can hold it.

The lessons live on the page Lessons From codekiln's Hand Edits, `logseq-gardener-docs/pages/lsg___Ref___Hand-Edit-Lessons.md`. Read that page and the rule Write docs pages the way codekiln edits them, `.rulesync/rules/docs-garden-voice.md`, before you start.

## Procedure

1. **Find the edits.** Run `mise run style:harvest`. It lists commits on `main` that change prose, have no pull request number in their subject and whose short hash the lessons page doesn't name; a commit codekiln made in GitHub's web editor looks like `docs: update logseq-gardener-docs/pages/…`. Drop any that an agent made. A pull request that preserves codekiln's edits is often squash-merged, so its commits never appear on `main`; name it directly.
2. **Read each pair.** Run `mise run style:harvest <commit>` for a commit, `mise run style:harvest '#<number>'` for a pull request, or `mise run style:harvest <a>..<b>` for a range. It prints each changed passage of a Markdown file as a before and an after, and each new page in full.
3. **Write the lesson.** For each pair, name the kind of mistake the before makes, not the instance. Say it in one sentence of what to do. If a lesson on the page already covers it, add the pair to that lesson as another example. Otherwise add a numbered lesson with the source, the before, the after and where the lesson lives. Quote both sides exactly; a pair that is too long to quote gets a one-line description of each side.
4. **Put the lesson where agents read it.**
   - A lesson for any docs page goes in `.rulesync/rules/docs-garden-voice.md`, under the heading it fits, with the instance only as the example in its "Why:". Then run `rulesync generate`.
   - A lesson only about the book also goes in `experiments/neovim-tutorial/book-style.md`.
   - Edits to the book also get an entry in the Feedback Ledger on `logseq-gardener-docs/pages/lsg___LazyVim-Logseq-Book-Plan.md`, which links the lessons.
5. **Add a check only when no page you'd accept matches it.** When the before is a sentence an agent may write again word for word, add the shortest part of it that only that sentence uses to "Sentences codekiln rewrote" on the lessons page, as `- "text": rule; see lesson N`. Run `python3 .mise/tasks/docs/docs.py`: it fails when a page still holds the text, so remove any line that matches a page where the text is fine. A wider pattern, such as a code span in a heading, becomes a check in `.mise/tasks/docs/docs.py` only when it matches no page you'd accept.
6. **Record the source.** Add the pull request or the commits' short hashes to Sources on the lessons page, so `mise run style:harvest` stops listing them.
7. **Keep each lesson marked as unconfirmed until codekiln confirms it.** The lessons page says agents drew the lessons and codekiln hasn't confirmed them. When codekiln corrects a lesson, change it and say so in the lesson.
8. **List what you left out.** Under the source, name each rewording that gave no lesson, so the next session can see it was read.
