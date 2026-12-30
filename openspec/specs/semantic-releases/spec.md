## Purpose

Prepare tested semantic versions and checksummed native distributions.

## Requirements

### Requirement: Conventional Emoji titles

Pull request checks SHALL validate emoji/type pairing and support feature, fix, breaking, and non-release titles.

#### Scenario: Invalid title

- **WHEN** a pull request title omits its emoji or pairs an emoji with the wrong type
- **THEN** the title check fails with a correction message

### Requirement: Release preparation

release-plz SHALL prepare version and changelog changes and tags in Git-only mode with tested pre-1.0 and post-1.0 release impact.

#### Scenario: Version impact

- **WHEN** release tests apply feature, fix, breaking, and documentation commits to fixture repositories
- **THEN** the resulting versions match the documented release policy

### Requirement: Checksummed distribution

A tag-driven cargo-dist workflow SHALL run repository checks before publishing configured native archives and SHA-256 checksums.

#### Scenario: Validate workflow

- **WHEN** a contributor runs the distribution check
- **THEN** cargo-dist validates the generated workflow and plans the configured native archives and checksums

### Requirement: Changelog section in pull request descriptions

The required `title` check SHALL check the `## Changelog` section of a pull request's description. The section SHALL be present and non-empty when the title's type is `feat`, `fix`, `perf` or `revert`, or the title marks a breaking change. The section SHALL hold either the single line `None` or bullets that each start with one of the verbs Added, Changed, Deprecated, Fixed, Improved, Made, Reduced, Removed or Renamed. The check SHALL run again when the title or description is edited.

#### Scenario: Releasing pull request without a section

- **WHEN** a pull request titled `🩹 fix(nvim): …` has no `## Changelog` section
- **THEN** the `title` check fails with a message that shows the section to add

#### Scenario: Bullet written for a reviewer

- **WHEN** a bullet in the section starts with a scope such as `*(nvim)*`, an emoji, or a word other than the allowed verbs
- **THEN** the `title` check fails and names the bullet and the allowed verbs

#### Scenario: Change a reader won't notice

- **WHEN** a releasing pull request's section is the single line `None`
- **THEN** the `title` check passes

#### Scenario: Non-releasing pull request

- **WHEN** a pull request titled `📝 docs: …` has no `## Changelog` section
- **THEN** the `title` check passes

#### Scenario: Description edited after the check failed

- **WHEN** the author adds a valid section to a pull request whose `title` check failed
- **THEN** the `title` check runs again and passes

### Requirement: Release notes list each pull request's Changelog bullets

`mise run release:write-changelog`, which the Prepare release workflow runs before it turns on auto-merge, SHALL replace each entry in the release pull request's newest `CHANGELOG.md` section with the bullets from the `## Changelog` section of the pull request the entry names, keeping the pull request number. It SHALL remove an entry whose section is `None`, SHALL keep an entry whose pull request has no section with its scope removed and its first letter capitalized, and SHALL write the section as one list without group headings, ordered by verb from Added to Fixed. The GitHub release notes SHALL carry the same entries.

#### Scenario: Release with a fix

- **WHEN** a release includes pull request #1262, whose section is `- Fixed \`.\` repeating the \`o\` that opens a block after its properties`
- **THEN** the release's `CHANGELOG.md` section and its GitHub release notes list `- Fixed \`.\` repeating the \`o\` that opens a block after its properties (#1262)`

#### Scenario: Pull request without a section

- **WHEN** a release includes a pull request merged before sections existed, with the entry `*(nvim)* start a block's first child from o and Enter (#1226)`
- **THEN** the section lists `- Start a block's first child from o and Enter (#1226)`

#### Scenario: Release pull request updated after another merge

- **WHEN** another pull request merges while the release pull request is open, and release-plz rewrites the release branch
- **THEN** the Prepare release workflow runs `mise run release:write-changelog` again, and release-plz keeps updating the same release pull request

### Requirement: A release pull request waits for the newest Prepare release run

The Prepare release workflow SHALL turn off auto-merge on every open release pull request, the ones whose branch starts with `release-plz-`, before it prepares anything. At its end it SHALL turn auto-merge on only when main's newest commit is the commit the run started from; otherwise it SHALL leave auto-merge off for the run of the newer commit to turn on.

#### Scenario: A pull request merges while the release pull request waits on its checks

- **WHEN** a release pull request has auto-merge on and a feature pull request merges into main
- **THEN** the Prepare release run for the merge turns auto-merge off before the release pull request can merge, adds the feature pull request's bullets, and turns auto-merge back on

#### Scenario: Two pull requests merge during one run

- **WHEN** a pull request merges into main while the Prepare release run for an earlier commit is running
- **THEN** the earlier run leaves auto-merge off, and the run for the newer commit adds both pull requests' bullets and turns auto-merge on

#### Scenario: Nothing merges during the run

- **WHEN** main's newest commit at the end of the run is the commit the run started from
- **THEN** the run turns on squash auto-merge for the release pull request, as before

### Requirement: Release commits stay out of crate changelogs

release-plz SHALL leave `🔖 release:` commits out of every changelog.

#### Scenario: Crate changelog after a release

- **WHEN** a release pull request merges and the next release is prepared
- **THEN** the library crates' changelogs have no `prepare v0.0.x` entry

### Requirement: Rerun release jobs that no runner took

When a `Release` run started by a version tag fails, a `Release retry` workflow SHALL rerun the run's failed jobs if every job that did not succeed or get skipped was cancelled with no runner and no steps, wait for the run to finish, and repeat until the run has had four attempts. It SHALL rerun nothing when a job failed, or was cancelled, after a runner took it, and nothing when a person cancelled the run.

#### Scenario: A macOS build gets no runner

- **WHEN** GitHub cancels a tag's macOS build job before any runner takes it, and every other build succeeds
- **THEN** `Release retry` reruns the cancelled job and the jobs that depend on it, and the release is published once a runner takes the job

#### Scenario: A build fails on a runner

- **WHEN** a tag's Release run has a job that failed after a runner took it
- **THEN** `Release retry` reruns nothing and fails, so a person looks at the failure

#### Scenario: A person cancels the run

- **WHEN** a person cancels a tag's Release run while macOS builds are still queued
- **THEN** `Release retry` does not run

#### Scenario: A pull request's Release run

- **WHEN** the `Release` workflow runs in plan mode on a pull request
- **THEN** `Release retry` does not run

### Requirement: Apple silicon archive builds on the Intel Mac runner

`dist-workspace.toml` SHALL build the `aarch64-apple-darwin` archive on the `macos-15-intel` runner with host `x86_64-apple-darwin`, so both macOS archives use one runner queue.

#### Scenario: Plan a release

- **WHEN** dist plans a release
- **THEN** the `aarch64-apple-darwin` build in the artifacts matrix runs on `macos-15-intel` with host `x86_64-apple-darwin`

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
