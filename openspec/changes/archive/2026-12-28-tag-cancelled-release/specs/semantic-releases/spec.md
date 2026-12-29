## ADDED Requirements

### Requirement: Tag a merged release even when its run is cancelled

The Prepare release workflow's `release-preparation` concurrency group keeps one waiting run, and GitHub cancels it when a newer push queues another. With `release_always = false`, `release-plz release` tags only when the newest commit belongs to a release pull request, so a cancelled run leaves that release's version untagged.

After `release-plz release`, `mise run release:publish` SHALL run `mise run release:tag-missing`. When the version in `Cargo.toml` has no `v<version>` tag on the remote, `release:tag-missing` SHALL create an annotated tag on the newest commit whose `Cargo.toml` has that version while its parent's has another, and push it, with the release app's token in CI so the tag starts the Release workflow. When the tag exists, it SHALL do nothing. When it cannot read the remote's tags, it SHALL fail without creating a tag, and `release:publish` SHALL warn and go on. `mise run ci` SHALL run `mise run release:tag-missing-test`.

#### Scenario: The run of a release merge was cancelled

- **WHEN** `Cargo.toml` says `0.0.2`, the commit that set it has no tag, and later commits are on top, one of which rewrites `Cargo.toml` without changing the version
- **THEN** `release:tag-missing` pushes `v0.0.2` on the commit that set the version

#### Scenario: The version already has its tag

- **WHEN** the remote already has `v0.0.2` and `Cargo.toml` says `0.0.2`
- **THEN** `release:tag-missing` creates and pushes no tag

#### Scenario: The remote cannot be read

- **WHEN** `release:tag-missing` cannot reach the remote
- **THEN** it fails and creates no tag
