## Why

When GitHub cancels the Prepare release run of a merged release pull request, its version never gets a tag. release-plz then prepares the same version again, and the Changelog bullets of the pull requests merged in between never reach `CHANGELOG.md` or the release notes. v0.0.203 lost the bullets of [PR #1649 · feat(lsp): show how many blocks reference a block in a code lens](https://github.com/codekiln/logseq-gardener/pull/1649) this way ([Issue #1701 · Tag a merged release even when its Prepare release run is cancelled](https://github.com/codekiln/logseq-gardener/issues/1701)).

## What Changes

- After `release-plz release`, the Prepare release workflow tags the version in `Cargo.toml` when that version has no tag yet, on the commit that set the version, and pushes the tag with the release app's token so the Release workflow starts.
- A test checks the step on a throwaway repository: an untagged release commit under later commits gets its tag, and a tagged version gets none.

## Capabilities

### New Capabilities

### Modified Capabilities

- `semantic-releases`: adds a requirement that each merged release pull request's version gets its tag even when the run of its own merge commit is cancelled.

## Impact

- `.mise/tasks/release/publish`, a new `.mise/tasks/release/tag-missing` and its test `.mise/tasks/release/tag-missing-test`, run by `mise run ci`.
- `lsg/Releases` in the docs graph, and today's journal.
