---
root: false
targets: ["*"]
description: "Write a Changelog section in each pull request description, for the people who upgrade lsg"
---

# Write changelog entries for readers

A person who upgrades `lsg` reads the changelog to learn what changed for them. codekiln wants entries like [Claude Code's changelog](https://github.com/anthropics/claude-code/blob/main/CHANGELOG.md): short bullets that say what the reader can now do, or what no longer goes wrong.

Each pull request description has a `## Changelog` section. When a release is prepared, `mise run release:write-changelog` copies its bullets into `CHANGELOG.md`, and cargo-dist copies them from there into the GitHub release notes. The required `title` check runs `mise run pr:changelog`, which needs the section on a `feat`, `fix`, `perf`, `revert` or breaking pull request.

```markdown
## Changelog

- Added `<leader>sp` to pick a page by name from any buffer
- Fixed `.` repeating the `o` that opens a block after its properties
```

- Start each bullet with Added, Improved, Made, Changed, Renamed, Reduced, Deprecated, Removed or Fixed.
- Say what the reader can do or sees, not what the code does. Name the key, command, setting or file in backticks.
- For a fix, describe the problem the reader had, as Claude Code does: "Fixed `lsg build` failing when a page title has a colon".
- Write one bullet for each change a reader would notice. Leave out tests, refactoring and CI.
- Leave out the type, the scope, emoji and the pull request number. `mise run release:write-changelog` adds the number when it copies the bullet into `CHANGELOG.md`.
- When a reader won't notice the change, write the single line `None` under the heading.

Write the entry before you merge the pull request. The merge starts the Prepare release workflow, which copies each description's bullets into the release pull request and then turns on auto-merge, so the release can merge before anyone looks again. To change an entry after that, edit the description and run `gh workflow run prepare-release.yml` before the release pull request merges. After a release, fix `CHANGELOG.md` in a pull request and the release notes with `gh release edit`.
