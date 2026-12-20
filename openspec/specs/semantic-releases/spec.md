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

### Requirement: Release commits stay out of crate changelogs

release-plz SHALL leave `🔖 release:` commits out of every changelog.

#### Scenario: Crate changelog after a release

- **WHEN** a release pull request merges and the next release is prepared
- **THEN** the library crates' changelogs have no `prepare v0.0.x` entry
