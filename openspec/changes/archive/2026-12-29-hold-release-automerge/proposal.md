## Why

v0.0.204 shipped without the Changelog bullet of [PR #1654 · show recent journals one after another with \ja](https://github.com/codekiln/logseq-gardener/pull/1654). The pull request merged at 01:52:57, a Prepare release run started at 01:53:01 to add its bullet to the release pull request, and auto-merge merged the release pull request at 01:53:49, before that run finished. Auto-merge stays on from the earlier run, so nothing holds the release pull request while a newer run updates it. [Issue #1717 · Release PR merges before its Prepare release run adds a just-merged pull request's bullet](https://github.com/codekiln/logseq-gardener/issues/1717) tracks it.

## What Changes

- Each Prepare release run turns off auto-merge on open release pull requests as its first step, before it checks out or prepares anything.
- The run turns auto-merge back on at its end only when main's newest commit is still the commit the run started from. When main has moved, the run for the newer commit, queued behind it in the same concurrency group, adds the newer bullets and turns auto-merge on.

## Capabilities

### New Capabilities

### Modified Capabilities
- `semantic-releases`: a release pull request merges only with the bullets of every pull request merged before it.

## Impact

- `.github/workflows/prepare-release.yml`: a new first step and a guard on the auto-merge step.
- A release pull request can't merge during a Prepare release run; it merges a few minutes later than before when pull requests merge close together.
