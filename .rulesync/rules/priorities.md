---
root: false
targets: ["*"]
description: "The standing priority for work on lsg: the LazyVim Logseq book"
---

# Standing priority: the LazyVim Logseq book

codekiln set this priority on 2026-12-19, after asking agent sessions on more than one computer to keep the book moving.

When you choose work on `lsg`, choose the LazyVim Logseq book first:

1. List the book's open pull requests with `gh pr list --search 'book in:title'`, and move each one toward merge: answer its review comments, fix its failing checks and resolve its conflicts.
2. Then write the next lesson from the plan in [PR #1271 · docs(openspec): plan the LazyVim Logseq book as one design](https://github.com/codekiln/logseq-gardener/pull/1271), which carries out [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199).

codekiln's comments on the book are the only record of what they asked for, so read every one before you write or revise a lesson, and apply each that still applies. They are on [Issue #839 · Help people learn lsg in LazyVim with a tutorial series on the docs site](https://github.com/codekiln/logseq-gardener/issues/839), on [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199), and on the book's pull requests, merged ones included: `gh pr list --state all --search 'book in:title'` lists them.

Claim each piece of work with `mise run work:claim` before you start it, and keep the name and details of your computer out of what you write, as [Claim work before starting it](work-claims.md) says.
