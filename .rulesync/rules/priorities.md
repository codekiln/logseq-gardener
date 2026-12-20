---
root: false
targets: ["*"]
description: "The standing priorities for work on lsg: the LazyVim Logseq book, open pull requests that must not go stale, merging without waiting on codekiln, and choosing the next work when nothing else is asked"
---

# Standing priorities for work on lsg

## Write the LazyVim Logseq book

When you choose work on `lsg`, choose the LazyVim Logseq book first:

1. List the book's open pull requests with `gh pr list --search 'book in:title'`, and move each one toward merge: answer its review comments, fix its failing checks and resolve its conflicts.
2. Once every open pull request has a worker, as the next section says, write the next lesson from the plan in [PR #1271 · docs(openspec): plan the LazyVim Logseq book as one design](https://github.com/codekiln/logseq-gardener/pull/1271), which carries out [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199).

A new session does not see codekiln's earlier comments on the book, so read every one before you write or revise a lesson, and act on each one that still holds. They are on [Issue #839 · Help people learn lsg in LazyVim with a tutorial series on the docs site](https://github.com/codekiln/logseq-gardener/issues/839), on [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199), and on the book's pull requests, merged ones included: `gh pr list --state all --search 'book in:title'` lists them. The Feedback Ledger section of [Plan for the LazyVim Logseq Book](../../logseq-gardener-docs/pages/lsg___LazyVim-Logseq-Book-Plan.md) lists each comment codekiln has made on the book with the lesson or rule that answers it: start there, add any newer comment to it, and before a book pull request merges, check its text against every entry and record the check in the pull request. Give the ledger's link to the agent that runs the `codekiln-review` skill's review.

Before you start a new issue, claim it with `mise run work:claim`, as [Claim work before starting it](work-claims.md) says. A worker that a manager sends to an open pull request needs no claim, because the open pull request already holds the issue. Keep the name and details of your computer out of everything you write.

codekiln set this priority on 2026-12-19, after asking agent sessions on more than one computer to keep the book moving.

## Finish open pull requests before starting new issues

Merge or close the open pull requests before anyone starts a new issue. Among them, the book's pull requests come first.

- Before a manager starts a worker on a new issue, the manager runs `gh pr list` and gives a worker to each open pull request that no session is working on. The worker answers its review comments, fixes its failing checks and resolves its conflicts, and merges it as the next section says. If the work is no longer wanted, the worker closes the pull request with a comment that says where the work went.
- When a pull request has had no commit, review or comment for eight hours, it is stale, and the manager gives it a worker without waiting for codekiln. Eight hours is also when a claim branch expires in [Claim work before starting it](work-claims.md).
- When a session stops before its pull request merges, it comments on the pull request with what the pull request still needs, as [Claim work before starting it](work-claims.md) says. A session that has a manager also sends the manager the pull request's link.

codekiln set this priority on 2026-12-19, after seeing how many pull requests were open and unmerged.

## Merge without waiting on codekiln

codekiln gives feedback on merged, released work, so a pull request keeps moving without them.

- When a review comment questions design or behavior, take the option you recommend, and record the choice and the reason in the pull request's description.
- Merge once no review thread is open and CI passes.
- When codekiln gives feedback on merged work, open a new issue for it that links to where codekiln wrote it.
- A pull request waits on codekiln only for a decision that is always theirs: credentials, production, an outward action in their name, or anything auto mode guards.

codekiln set this priority on 2026-12-19: "i would prefer to get full drafts, fully merged and released, and then provide feedback on those, rather than hold up the pr process. i want things to move along at a good clip."

## Keep improving lsg when nothing else is asked

When codekiln has asked for nothing else, a manager keeps work on `lsg` going and chooses what comes next.

- The manager keeps two or three workers going. Whenever a worker finishes, the manager picks the next best item and gives it a worker.
- The manager picks in this order: the book and the open pull requests, as the sections above say; then these large issues: [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306), [Issue #1301 · Add a rule for turning a Logseq feature into idiomatic LazyVim](https://github.com/codekiln/logseq-gardener/issues/1301) and [Issue #955 · Audit what Logseq Desktop can do that Neovim with lsg can't](https://github.com/codekiln/logseq-gardener/issues/955); then the rest of the open issues.
- The manager skips any issue that another session has claimed, and the worker claims its issue with `mise run work:claim <issue>` before it starts, as [Claim work before starting it](work-claims.md) says, so each computer works on its own issues.
- When a message arrives saying the manager's session has sat idle, the manager picks the next best item and gives it a worker, the same as when a worker finishes.

codekiln set this priority on 2026-12-20: "make sure that this computer is regularly working on logseq gardener stuff, trying to improve it periodically. I don't want to specify exactly what, but you know, like, it should try to pick the next best thing, and it should keep sequencing it."
