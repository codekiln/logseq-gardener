## Context

The Prepare release workflow runs on every push to main in the `release-preparation` concurrency group, which queues runs without cancelling them. Each run updates the release pull request and turns squash auto-merge on. Auto-merge then stays on, so a release pull request whose checks pass can merge while a newer run is still adding bullets, as v0.0.204 did.

## Goals / Non-Goals

**Goals:**
- A release pull request merges only after the run for main's newest commit has written its bullets.

**Non-Goals:**
- Changing how bullets are written, or the post-release notes check from [PR #1719 · fail when a release's notes miss a CHANGELOG bullet](https://github.com/codekiln/logseq-gardener/pull/1719), which stays as a backstop.

## Decisions

- **Turn auto-merge off first, in the workflow.** The step runs right after the app token is made, before checkout, so the window between a merge into main and auto-merge going off is the time a run takes to start. A branch rule that requires a release pull request to be up to date with main would close the window fully, but it applies to every pull request and would make each one wait on an update after any other merge.
- **Turn auto-merge on only from the run of main's newest commit.** A run compares main's newest commit with `GITHUB_SHA` before it turns auto-merge on. A queued run for a newer commit will start next and finish the job, so the older run leaves it off. A run started by `workflow_dispatch` starts from main's newest commit and behaves the same way.

## Risks / Trade-offs

- A pull request that merges in the seconds before a run turns auto-merge off can still be raced. The post-release notes check reports that case.
- When the newest run fails before its last step, auto-merge stays off and the release pull request waits for the next merge or a manual `gh workflow run prepare-release.yml`.
