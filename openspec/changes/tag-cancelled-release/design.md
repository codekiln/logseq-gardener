## Context

`mise run release:publish` runs `release-plz release`, which tags only when the newest commit on `main` belongs to a release pull request (`release_always = false`). GitHub cancels a waiting run in the workflow's concurrency group when a newer push queues one, so the run of a release pull request's merge can be cancelled before it starts. The next runs see a newer commit and tag nothing ([Issue #1701 · Tag a merged release even when its Prepare release run is cancelled](https://github.com/codekiln/logseq-gardener/issues/1701)).

## Goals / Non-Goals

**Goals:**

- Every version a release pull request merges gets its tag, on the commit that set it.

**Non-Goals:**

- Changing how release-plz prepares the release pull request or writes changelogs.

## Decisions

**A tagging step of our own, not `release_always = true`.** With `release_always = true`, release-plz tags the newest commit of `main` whenever the version is untagged, which puts the tag on a later commit than the release and includes changes the release notes don't list. The behavior of release-plz's `release_always` can only be checked against GitHub. A short step that tags the commit that set the version is exact and can be tested on a throwaway repository.

**Push with the release app's token.** A tag pushed with the workflow's own token starts no workflow, so the step pushes with the app token the workflow already creates for release-plz.

**Run after `release-plz release`, and warn on failure.** When release-plz tags, the step finds the tag on the remote and does nothing. When the step cannot read the remote or finds no commit, it warns and lets the workflow prepare the next release pull request.

**Tag the commit whose parent has another version.** A later commit can rewrite the version line without changing the version, so the step reads the version at each commit that changed `Cargo.toml` and takes the newest one whose parent had another version.

## Risks / Trade-offs

- [Someone edits the version line by hand outside a release pull request] → The step tags the commit that changed the version, so the tag still matches what `Cargo.toml` says.
