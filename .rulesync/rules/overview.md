---
root: true
targets: ["*"]
description: "codekiln/logseq-gardener project instructions"
---

First-time setup: `mise run setup`, once in a fresh clone. A new worktree of a set-up clone
needs nothing: the clone's Git hooks are shared, and the post-checkout hook generates the AI
configuration. The task is safe to rerun.

## OpenSpec

Use OpenSpec for planned changes. Before creating or editing OpenSpec artifacts, load the
matching OpenSpec skill from `.rulesync/skills/` and follow the artifact instructions
returned by the OpenSpec CLI. Do not invent the document format from memory.

Before using OpenSpec, resolve the local preferences repository with
`ghq list --full-path --exact github.com/codekiln/logseq-encode-garden`, then read and
follow `pages/My___Pref___Dev___AI___OpenSpec.md`. That page,
`My/Pref/Dev/AI/OpenSpec`, is the central source for the user's OpenSpec authoring
preferences. Follow the relevant preferences and principles it links to when drafting
and reviewing artifacts.

When archiving an OpenSpec change, always run the spec-sync workflow before moving the
change into the archive. Do not offer archive without syncing as a routine option.

For each OpenSpec implementation PR, create or reuse an actual GitHub cleanup sub-issue under its implementation issue. Record the source PR and exact change name. After the implementation merges into main, follow `lsg/How-To/Finish-an-OpenSpec-Change-After-Merge` in `logseq-gardener-docs/pages/lsg___How-To___Finish-an-OpenSpec-Change-After-Merge.md` from a fresh main worktree: verify completion, sync every delta capability inline, verify the resulting requirements, archive, validate, and submit a separate follow-up PR. Keep the cleanup child open until the follow-up PR merges.

Project-level AI configuration is generated from `.rulesync/`. Edit the RuleSync source,
then run `rulesync generate`; do not hand-edit generated tool files.

## Communication

Before writing or revising repository documentation or other project prose, read and
apply `.rulesync/rules/communication-style.md`. It defines plain language,
reader-centered information order, progressive disclosure for human and agent readers,
and the language to remove.

After changing `README.md`, run both `assess-readme-style` and
`assess-readme-purpose`. Resolve every reported problem or record the accepted
exception and its reason before considering the README change complete.

## mise

Use mise to manage project tools, environment settings, and tasks. Prefer executable file
tasks under `.mise/tasks/` to inline TOML tasks. Give each file task a `#MISE description`
and use `#USAGE` metadata for arguments and flags.

To test a change to `lsg`, run `mise run build:release` and then `./target/release/lsg`, in place: never copy the build out of the worktree. To try it in LazyVim, run `mise run nvim:try`. When you are unsure or blocked, run `mise run try:doctor`; `.paved/build-and-try/` has the commands, the guards and the lessons from earlier agents, and you add a lesson there when a try surprises you. A bare `lsg` can run a globally installed release instead, because mise shims ignore the checkout's `_.path` entry.

## ghq

Many CLI tools that are relevant to this project are likely installed locally; use `ghq list --full-path | rg <item>` to find where. Feel free to update the git references on any of them.

### example command lines to emulate or analyze
- `gh`
- `mise` and `usage` (rg for `jdx` for all of Jeff Dickey's CLIs)
- `ripgrep`
- `rulesync`

### guidelines and standards relevant to ghq
- `agentskills`
- `cli-guidelines`
