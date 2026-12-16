# Proposal

## Why

A visitor who has never used Logseq should learn from the README what `lsg` does, whether it suits them and how to install it, with links to the documentation site for the rest. The README on `main` assumes in its first sentence that the reader knows Logseq, an app fewer people know each year. The README's Project status section repeats what GitHub already shows: the release binaries, the CI link and the maintainer. codekiln asked for a rewrite on 2026-12-16 in [Issue #1145 · Rewrite the README for readers who don't know Logseq](https://github.com/codekiln/logseq-gardener/issues/1145). The `repository-readme` spec requires the status, maturity and maintainer text, so the spec changes with the README.

## What Changes

- Rewrite `README.md`: explain the note format without assuming Logseq, state who `lsg` is for and who it is not for, install with mise and the Neovim plugin, then one short section per use, each linking to its page on the documentation site.
- Remove the Project status section and the claims about maturity, release targets, CI and the maintainer.
- Change the `repository-readme` requirements to match, and update the `assess-readme-purpose` skill so it asks the same questions as the spec.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `repository-readme`: the README explains the note format before it uses Logseq's terms, says who `lsg` is for and who it is not for, and gives each use a section that links its guide on the documentation site. The README drops the maturity, maintainer, release-target and CI claims, and its runnable example becomes `lsg --version`.

## Impact

`README.md`, `.rulesync/skills/assess-readme-purpose/SKILL.md` and its generated copies, and `openspec/specs/repository-readme/spec.md` at archive. `mise run docs:check` still runs every `sh` block and checks every site link.

## Citations

- [My/Pref/Writing/Use Plain language](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Writing___Use%20Plain%20language.md)
- [My/AI/Rule/How to Communicate Effectively With Me/Trim Filler](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___AI___Rule___How%20to%20Communicate%20Effectively%20With%20Me___Trim%20Filler.md)
- [My/Principle/Favor Readers Over Writers](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Principle___Favor%20Readers%20Over%20Writers.md)
