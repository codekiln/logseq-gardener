---
root: false
targets: ["*"]
description: "Claim an issue before working on it so computers and agent sessions do not duplicate work"
---

# Claim work before starting it

Several computers and agent sessions work on `lsg` at the same time. GitHub is the shared record of who is doing what.

1. Before you choose work, run `mise run work:claim --list` and `gh pr list`. Skip anything claimed or already in a pull request.
2. Claim the issue with `mise run work:claim <issue>`. If it exits non-zero, someone else has the issue; pick another. Work with no issue gets an issue first, so it can be claimed.
3. Do the work on a branch for that issue. Put `Closes #<issue>` or `Refs #<issue>` in the pull request.
4. When the pull request merges, the issue closes and the claim is no longer needed. When you stop without finishing, run `mise run work:claim --release <issue>` and say where you left off in a comment.

A claim with no open pull request counts as abandoned after eight hours, and the next session may take it over.
