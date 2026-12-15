## Why

A fresh clone of `lsg` needs its pinned tools, Git hooks, generated AI configuration and Rust dependencies before `mise run ci` passes, and nothing names the steps in one place. codekiln's repositories now share one command for this, `mise run setup` ([My/Pref/Dev/Repo/Setup](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Repo___Setup.md), [Issue #1040](https://github.com/codekiln/logseq-gardener/issues/1040)).

## What Changes

- `.mise/tasks/setup` runs `mise install`, `lefthook install`, `rulesync generate` and `cargo fetch --locked`, and is safe to run again.
- `README.md`, `CONTRIBUTING.md` and the generated agent instructions (from `.rulesync/rules/overview.md`) say "First-time setup: `mise run setup`", once in a fresh clone, and that a new worktree of a set-up clone needs nothing.
- The contributor guides in `logseq-gardener-docs/` name `mise run setup` in their prerequisites in place of `mise install`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `project-workflow`: one command sets up a checkout.

## Impact

- New `.mise/tasks/setup`; README, CONTRIBUTING, `.rulesync/rules/overview.md` and contributor guide prerequisites change. No Rust code changes.

## Citations

- [My/Pref/Dev/Repo/Setup](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___Repo___Setup.md)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
