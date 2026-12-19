---
root: false
targets: ["*"]
description: "Claim an issue before working on it so computers and agent sessions do not duplicate work"
---

# Claim work before starting it

Several computers and agent sessions work on `lsg` at the same time. GitHub is the shared record of who is doing what.

1. Before you choose work, run `mise run work:claim --list` and `gh pr list`. Skip anything claimed or already in a pull request.
2. Claim the issue with `mise run work:claim <issue>`. If it exits non-zero, someone else has the issue; pick another. An assignee, an open or draft pull request that links the issue, and a branch named `ghi-<issue>-…` or `<issue>-…` each count as a claim. Work with no issue gets an issue first, so it can be claimed.
3. Do the work on a branch named `ghi-<issue>-<short-name>`. Push it and open a draft pull request early, with `Closes #<issue>` or `Refs #<issue>` in its description.
4. When the pull request merges, the issue closes and the claim is no longer needed. When you stop without finishing, run `mise run work:claim --release <issue>`.

Do not claim with a comment, and leave no comment in routine work. Write one short comment only when you hand the issue to someone else, saying where you left off. Say nothing in the repository about the computer you run on.

A claim with no open pull request counts as abandoned after eight hours, and the next session may take it over.
