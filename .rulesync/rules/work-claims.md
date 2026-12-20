---
root: false
targets: ["*"]
description: "Claim an issue before working on it so computers and agent sessions do not duplicate work"
---

# Claim work before starting it

Several computers and agent sessions work on `lsg` at the same time. GitHub is the shared record of who is doing what.

1. Before you choose work, run `mise run work:claim --list`, `gh issue list --assignee '*'` and `gh pr list`. Skip anything claimed, assigned or already in a pull request. `--list` shows only issues with a `claim/<issue>` branch; `mise run work:claim <issue>` also checks the issue's assignee and branches.
2. Claim the issue with `mise run work:claim <issue>`. If it exits non-zero, someone else has the issue; pick another. An assignee, an open or draft pull request that links the issue, and a branch named `ghi-<issue>-…` or `<issue>-…` each count as a claim. Work with no issue gets an issue first, so it can be claimed.
3. Do the work on a branch named `ghi-<issue>-<short-name>`. Push it and open a draft pull request after your first commit, with `Closes #<issue>` or `Refs #<issue>` in its description, so other sessions find the work with `gh pr list`.
4. When the pull request merges, the issue closes and the claim is no longer needed. When you stop without finishing, run `mise run work:claim --release <issue>`. If you opened a draft pull request, leave it and its branch in place and comment on the pull request with where you left off. The open draft keeps the issue claimed, so the next session picks another issue. A manager may give the draft to a worker as soon as the session that opened it has stopped, or once the draft has had no commit, review or comment for eight hours, as [Standing priorities for work on lsg](priorities.md) says.

Write a comment only when you hand work to the next session, on its pull request, saying where you left off. `mise run work:claim` records the claim with a branch and a label. This repository is public, so keep the name and details of your computer out of everything you write in it.

Each kind of claim ends in its own way. The `claim/<issue>` branch that `mise run work:claim` creates counts as abandoned eight hours after the task added the `status: in progress` label, as long as no pull request is open, and the next session may then take it over. When that branch has no `status: in progress` label, `mise run work:claim` cannot tell how old the claim is, so the issue stays claimed until a person deletes the branch. A `ghi-<issue>-…` or `<issue>-…` branch counts as a claim while it has an open pull request or a commit from the last eight hours, so a branch that a crashed session left behind stops counting after eight hours. An open pull request that links the issue keeps the issue claimed until someone merges or closes the pull request. A person assigns an issue on purpose, so the issue stays claimed until someone removes the assignee.
