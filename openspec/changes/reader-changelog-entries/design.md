## Context

The release pipeline works this way today:

1. A pull request squash-merges into `main`. Its title becomes the commit subject.
2. The Prepare release workflow runs release-plz, which opens or updates a release pull request. release-plz writes each releasing commit's subject into `CHANGELOG.md`, grouped under `### Added`, `### Fixed` and similar headings. The workflow then turns on auto-merge for that pull request.
3. When the release pull request merges, release-plz tags the version. The Release workflow runs cargo-dist, which copies that version's `CHANGELOG.md` section into the GitHub release notes.

So `CHANGELOG.md` is the only source for both places a reader looks, and its text is the pull request title.

The options weighed:

| Option | Who writes the entry | When | Drawback |
| --- | --- | --- | --- |
| A `## Changelog` section in each pull request description, copied in at release time | The pull request's author | While making the change | Needs a step in the release workflow and a check |
| Put the entry in the squash commit body, and set the repository to use the description as that body | The pull request's author | While making the change | Changes how every merge in the repository works; a later edit to the description doesn't reach the commit; `gh pr merge --body` replaces it |
| An agent rewrites the release pull request's entries before merge | Whoever runs the agent | At release time | Someone has to remember to run the agent, and auto-merge doesn't wait for one |
| Better pull request titles | The pull request's author | While making the change | A title has to be short and name a type and scope; a reader-facing sentence doesn't fit beside them |

release-plz builds entries from Git commits. Its templates can read a commit's message and body, and the pull request's number, title and labels, but not the pull request's description ([git-cliff's `RemoteContributor`](https://github.com/orhun/git-cliff/blob/main/git-cliff-core/src/contributor.rs)). Reading the description therefore takes a step outside release-plz.

## Goals / Non-Goals

**Goals:**

- Every release's entries read like Claude Code's: one flat list of bullets, each starting with a verb such as Added, Fixed, Improved or Changed, naming the key, command or setting.
- Nobody has to remember anything: the required check asks for the section, and the release workflow copies it.
- An author gets the entry right before the pull request merges, because the required check reads it then. To change an entry after merge but before the release pull request merges, the author edits the description and runs `gh workflow run prepare-release.yml`.

**Non-Goals:**

- A docs-site page that renders the changelog. The GitHub release page and `CHANGELOG.md` are enough for now.

## Decisions

### The pull request description holds the entry

The author writes the entry while the change is fresh, and the reviewer sees it next to the code. The section is:

```markdown
## Changelog

- Fixed `.` repeating the `o` that opens a block after its properties
```

or, for a change a reader won't notice, the single line `None`. The squash-commit option was close. It needs no new release step, but it changes a repository-wide merge setting, and every agent that merges with `gh pr merge --body` would lose the entry without noticing.

### The required `title` check checks the section

`mise run pr:changelog` reads the description and fails, with a message that says how to fix it, when:

- the title's type is `feat`, `fix`, `perf` or `revert`, or the title marks a breaking change, and the section is missing or empty; or
- a bullet doesn't start with one of the allowed verbs (Added, Changed, Deprecated, Fixed, Improved, Made, Reduced, Removed, Renamed), or starts with a scope such as `*(nvim)*` or an emoji.

Other types, such as `docs` and `test`, don't release, so their section is optional. When present, it is checked the same way.

`title` is already a required check, so this needs no change to branch protection. The `title` job moves out of `ci.yml` into a workflow of its own that also runs when someone edits the title or description. GitHub doesn't rerun `ci.yml` on an edit, and adding the `edited` event to `ci.yml` would rerun every test for a text change. The job keeps the name `title`, so the required check keeps its name.

### The release workflow writes the entries into the release pull request

After release-plz opens or updates the release pull request, and before auto-merge is turned on, `mise run release:reader-entries --pr <number>` does this:

1. It reads `CHANGELOG.md` from the release branch and finds the newest version's section.
2. For each entry that ends in a pull request number, it reads that pull request's description and replaces the entry with the description's bullets, keeping the number. A `None` section removes the entry. An entry whose pull request has no section, such as one merged before this change, keeps its text with the scope removed and the first letter capitalized.
3. It removes the group headings and orders the bullets by verb, Added first and Fixed last, as Claude Code does.
4. It commits the new `CHANGELOG.md` to the release branch through GitHub's contents API with the release app's token.

The commit's author is the release app's bot account. release-plz closes a release pull request when someone other than a bot has added a commit to it ([`contributors_from_commits`](https://github.com/release-plz/release-plz/blob/main/crates/release_plz_core/src/git/forge.rs)), so a bot commit keeps release-plz updating the same pull request. Each later update force-pushes a fresh `CHANGELOG.md`, and the step runs again on it.

The section rewrite is a pure function of the old text and the descriptions, in a Python module with unit tests. The task only fetches and commits.

### Release pull requests leave the library crates' changelogs

release-plz lists the `🔖 release: prepare v0.0.x` commits in the crates' own changelogs as `Changed` entries, because they touch those crates' files. A commit parser that skips `release` commits removes them.

## Risks / Trade-offs

- [An author writes a bullet that passes the check but is still hard to read] → The RuleSync rule gives examples, and the codekiln-review skill reads the description.
- [The GitHub contents API refuses the commit, for example because the app lacks the permission] → The step fails the Prepare release run before auto-merge is turned on, so the release waits instead of shipping the old entries.
- [A release merges between the rewrite and a later update] → The release merged with the rewritten entries; the next release pull request starts from the new `main`.
- [Old pull requests have no section] → Their entries fall back to the cleaned title. The recent releases are rewritten by hand in this change.

## Migration Plan

Merge the change, then rewrite the recent releases' entries in `CHANGELOG.md` and their GitHub release notes with `gh release edit`. Rollback is removing the workflow step; release-plz then writes titles again.
