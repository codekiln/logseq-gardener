## Why

A person who upgrades `lsg` reads the changelog to learn what changed for them. Each entry today is a pull request's title, such as `*(nvim)* make . repeat the o that opens a block after its properties (#1262)`. The title is written for whoever reviews the pull request, so it doesn't tell a reader what they can now do. codekiln asked for entries like [Claude Code's changelog](https://github.com/anthropics/claude-code/blob/main/CHANGELOG.md), as a lasting preference ([issue #1280](https://github.com/codekiln/logseq-gardener/issues/1280)). Each Claude Code entry starts with Added or Fixed and names the key or command. The author of a change knows best what changed for a reader, so the entry belongs in the pull request, where a check can require it. Putting the entry in the squash commit's body was the close alternative; the table in [design.md's Context](design.md#context) compares it with the others.

## What Changes

- Each pull request that changes what a reader sees has a `## Changelog` section in its description, with bullets written for readers. A pull request that changes nothing a reader sees says `None`.
- The required `title` check also checks that section. It runs again when someone edits the description.
- The Prepare release workflow writes each merged pull request's bullets into the release pull request's newest `CHANGELOG.md` section, as one flat list, before the release merges. The GitHub release notes, which cargo-dist copies from `CHANGELOG.md`, get the same entries.
- Release pull requests no longer show up in the library crates' changelogs as "prepare v0.0.x" entries.
- The pull request template asks for the section, and a RuleSync rule tells every agent how to write it.
- The recent releases' entries and release notes are rewritten in the new style.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `semantic-releases`: the title check also checks the changelog section, and the Prepare release workflow copies Changelog bullets from pull request descriptions into the release notes.

## Impact

- `.github/workflows/ci.yml`, which loses its `title` job; `.github/workflows/pull-request-text.yml`, a new workflow that runs the `title` job whenever a pull request's title or description changes; and `.github/workflows/prepare-release.yml`.
- New `pr:changelog` and `release:write-changelog` mise tasks, with a Python module and tests under `scripts/release/`.
- `release-plz.toml` and `release-plz-post-1.toml`.
- `.github/pull_request_template.md`, `.rulesync/rules/`, `CHANGELOG.md` and the GitHub releases of the recent versions.

## Citations

- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
- [My/Pref/Writing/Use Plain language](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Writing___Use%20Plain%20language.md)
- [My/Principle/Simplify/Prefer Standards and Defaults](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Simplify___Prefer%20Standards%20and%20Defaults.md)
