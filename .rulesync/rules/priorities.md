---
root: false
targets: ["*"]
description: "The standing priorities for work on lsg: the LazyVim Logseq book, and open pull requests that must not go stale"
---

# Standing priorities for work on lsg

## Write the LazyVim Logseq book

When you choose work on `lsg`, choose the LazyVim Logseq book first:

1. List the book's open pull requests with `gh pr list --search 'book in:title'`, and move each one toward merge: answer its review comments, fix its failing checks and resolve its conflicts.
2. Then write the next lesson from the plan in [PR #1271 · docs(openspec): plan the LazyVim Logseq book as one design](https://github.com/codekiln/logseq-gardener/pull/1271), which carries out [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199).

A new session does not see codekiln's earlier comments on the book, so read every one before you write or revise a lesson, and act on each one that still holds. They are on [Issue #839 · Help people learn lsg in LazyVim with a tutorial series on the docs site](https://github.com/codekiln/logseq-gardener/issues/839), on [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199), and on the book's pull requests, merged ones included: `gh pr list --state all --search 'book in:title'` lists them.

Claim each piece of work with `mise run work:claim` before you start it, and keep the name and details of your computer out of what you write, as [Claim work before starting it](work-claims.md) says.

codekiln set this priority on 2026-12-19, after asking agent sessions on more than one computer to keep the book moving.

## Finish open pull requests before starting new issues

Merge or close the open pull requests before anyone starts a new issue. Among them, the book's pull requests come first.

- Before a manager starts a worker on a new issue, the manager runs `gh pr list` and gives each open pull request a worker that will merge it or close it.
- A pull request with no commit, review or comment for eight hours is stale, the same age at which a claim expires in [Claim work before starting it](work-claims.md). Give it a worker, or close it with a comment that says where the work went.
- A session that stops before its pull request merges writes in its manager's work log which pull request is open and what it still needs.

codekiln set this priority on 2026-12-19, after seeing how many pull requests were open and unmerged.
