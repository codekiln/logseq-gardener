---
root: false
targets: ["*"]
description: "The standing priorities for work on lsg: the LazyVim Logseq book, open pull requests that must not go stale, merging without waiting on codekiln, and choosing the next work when nothing else is asked"
---

# Standing priorities for work on lsg

## Fix a broken main first

When an issue labelled `main-broken` is open, CI fails on `main`, and a manager gives that issue a worker before any other work. The worker finds the pull request or pair of pull requests that broke `main`, fixes `main` in a new pull request, and merges it as "Merge without waiting on codekiln" below says. The Main health workflow (`.github/workflows/main-health.yml`) opens the issue when CI fails on `main`'s newest commit and closes it when CI passes again.

Pull requests can merge without being up to date with `main`, so two pull requests that each passed on their own can break `main` together. This priority keeps that rare break short. It was added on 2026-12-28 in [Issue #1335 · Let ready pull requests merge without falling behind main](https://github.com/codekiln/logseq-gardener/issues/1335).

## Write the LazyVim Logseq book

When you choose work on `lsg`, choose the LazyVim Logseq book first:

1. List the book's open pull requests with `gh pr list --search 'book in:title'`, and move each one toward merge: answer its review comments, fix its failing checks and resolve its conflicts.
2. Once every open pull request has a worker, as the next section says, write the next lesson from the plan in [PR #1271 · docs(openspec): plan the LazyVim Logseq book as one design](https://github.com/codekiln/logseq-gardener/pull/1271), which carries out [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199).

A new session does not see codekiln's earlier comments on the book, so read every one before you write or revise a lesson, and act on each one that still holds. They are on [Issue #839 · Help people learn lsg in LazyVim with a tutorial series on the docs site](https://github.com/codekiln/logseq-gardener/issues/839), on [Issue #1199 · Restructure the LazyVim Logseq book: navigate existing pages first, then write your own](https://github.com/codekiln/logseq-gardener/issues/1199), and on the book's pull requests, merged ones included: `gh pr list --state all --search 'book in:title'` lists them. The Feedback Ledger section of [Plan for the LazyVim Logseq Book](../../logseq-gardener-docs/pages/lsg___LazyVim-Logseq-Book-Plan.md) lists each comment codekiln has made on the book with the lesson or rule that answers it: start there, and add any newer comment to it. When you review a book pull request's diff before CI, as "Merge without waiting on codekiln" below says, check its text against every ledger entry and against the book's style in [book-style.md](../../experiments/neovim-tutorial/book-style.md), and record the ledger check in the pull request.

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

- Before you push for CI, review your own diff against [Communication style](communication-style.md), with at most one adversarial subagent, and fix what the review finds. For a book pull request, also check the text against every Feedback Ledger entry and `book-style.md`, and record the ledger check, as the book section above says. For a change to a page of the docs garden, also check it against [Write docs pages the way codekiln edits them](docs-garden-voice.md).
- When a review comment questions design or behavior, take the option you recommend, and record the choice and the reason in the pull request's description.
- Merge once no review thread is open and CI passes.
- When codekiln gives feedback on merged work, open a new issue for it that links to where codekiln wrote it.
- A pull request waits on codekiln only for a decision that is always theirs: credentials, production, an outward action in their name, or anything auto mode guards.

codekiln set this priority on 2026-12-19: "i would prefer to get full drafts, fully merged and released, and then provide feedback on those, rather than hold up the pr process. i want things to move along at a good clip."

codekiln added the self-review before CI on 2026-12-22, when they retired their separate review skill in [codekiln/dotfiles#1013 · Retire the codekiln-review skill](https://github.com/codekiln/dotfiles/issues/1013): its rounds of reviewers and writers put CI between rounds, when one agent should keep revising until the diff matches codekiln's style, and the rounds filled the agents' context windows.

## Keep improving lsg when nothing else is asked

When codekiln has asked for nothing else, a manager keeps work on `lsg` going and chooses what comes next.

- The manager keeps two or three workers going. Whenever a worker finishes, the manager picks the next best item and gives it a worker.
- The manager picks in this order: the book and the open pull requests, as the sections above say; then the next Logseq Desktop feature that LazyVim can't do yet, as "Close the gaps between Logseq Desktop and LazyVim, one at a time" below says; then [Issue #1306 · Epic: grow lsg into a live LazyVim and web editor with a plugin system like Logseq's](https://github.com/codekiln/logseq-gardener/issues/1306); then the rest of the open issues.
- The manager skips any issue that another session has claimed, and the worker claims its issue with `mise run work:claim <issue>` before it starts, as [Claim work before starting it](work-claims.md) says, so each computer works on its own issues.
- When a message arrives saying the manager's session has sat idle, the manager picks the next best item and gives it a worker, the same as when a worker finishes.

codekiln set this priority on 2026-12-20: "make sure that this computer is regularly working on logseq gardener stuff, trying to improve it periodically. I don't want to specify exactly what, but you know, like, it should try to pick the next best thing, and it should keep sequencing it."

## Close the gaps between Logseq Desktop and LazyVim, one at a time

When the book and the open pull requests each have a worker, the manager gives a worker the next Logseq Desktop feature that LazyVim with `lsg`'s plugin can't do yet, so codekiln never has to list the features. The worker finds that feature in the audit at [lsg/Ref/Logseq-Desktop-in-Neovim](../../logseq-gardener-docs/pages/lsg___Ref___Logseq-Desktop-in-Neovim.md): each row gives a Logseq feature, its status in Neovim and a **Learn it** link to where a reader learns it. Each feature is one worker and one pull request:

1. **Take the next gap.** Open the audit's index. It lists feature areas in order of how often codekiln uses each one in their journals. Go down the list to the first area marked Partly, Not yet or Page to come. For a Partly or Not yet area, open its page and take the first issue in its Gaps and plans table that no session has claimed, and claim it with `mise run work:claim <issue>`. For a Page to come area, write the area's page in the shape of the [Outline editing page](../../logseq-gardener-docs/pages/lsg___Ref___Logseq-Desktop-in-Neovim___Outline-Editing.md), and open an issue for each gap you list in its Gaps and plans table. [Issue #955 · Audit what Logseq Desktop can do that Neovim with lsg can't](https://github.com/codekiln/logseq-gardener/issues/955) tracks the pages still to write.
2. **Build it the LazyVim way.** Follow [Turn a Logseq feature into idiomatic LazyVim](logseq-to-lazyvim.md), and [Logseq parity](logseq-parity.md) when the feature decides which pages `lsg` knows.
3. **Try it on a real garden.** Run `mise run nvim:try --garden <path>` with a garden codekiln keeps, such as `logseq-encode-garden`: it starts LazyVim with your build on a copy of the garden inside your worktree. Use the feature on pages like the ones codekiln writes in their journals. Never try it in codekiln's own checkout.
4. **Update the audit and the user guide in the same pull request.** Set the row's status and its Learn it link. Add the feature where a reader would look to learn it: the book lesson that covers its area, a How To, or the Neovim Cheat Sheet. In a book lesson, mark a feature that isn't built yet with one paragraph that starts `**Not yet:**` and spells keys the way the book spells them, such as `` **Not yet:** Logseq zooms into a block with `Alt-Right`; Neovim can't yet. See [Issue #1326 · Zoom into a block and out again](https://github.com/codekiln/logseq-gardener/issues/1326). ``

`mise run docs:check` fails when an audit row has no status or no Learn it link, and when a key or `:Lsg` command the plugin adds appears in no row marked Works or Partly. A pull request that adds a key therefore adds the key to the audit.

When the Logseq way doesn't fit Neovim, mark the row Won't do and link the decision with its reason, such as the issue closed as not planned. When codekiln wants a feature to work differently from Logseq, [Turn a Logseq feature into idiomatic LazyVim](logseq-to-lazyvim.md) says how to build the difference.

codekiln set this priority on 2026-12-20, in [Issue #1356 · Run a regular Logseq-to-LazyVim parity loop, and keep every feature in the user guide](https://github.com/codekiln/logseq-gardener/issues/1356): "I want there to be a regular process that converges on feature parity between logseq desktop and LazyVim with the LSG NeoVim plugin installed, without me having to specify every last little thing."
