---
root: false
targets: ["*"]
description: "Claim an issue before working on it so computers and agent sessions do not duplicate work"
---

# Claim work before starting it

Several computers and agent sessions work on `lsg` at the same time. GitHub is the shared record of who is doing what.

1. Before you choose work, run `mise run work:claim --list` and `gh pr list`. Skip anything claimed or already in a pull request.
2. Claim the issue with `mise run work:claim <issue>`. If it exits non-zero, someone else has the issue; pick another. An assignee, an open or draft pull request that links the issue, and a branch named `ghi-<issue>-…` or `<issue>-…` each count as a claim. Work with no issue gets an issue first, so it can be claimed.
3. Do the work on a branch named `ghi-<issue>-<short-name>`. Push it and open a draft pull request after your first commit, with `Closes #<issue>` or `Refs #<issue>` in its description, so other sessions find the work with `gh pr list`.
4. When the pull request merges, the issue closes and the claim is no longer needed. When you stop without finishing, run `mise run work:claim --release <issue>`.

Comment on an issue only when you hand it to someone else, and say in that comment where you left off. `mise run work:claim` records the claim with a branch and a label. This repository is public, so keep the name and details of your computer out of everything you write in it.

A claim with no open pull request counts as abandoned after eight hours, and the next session may take it over.
