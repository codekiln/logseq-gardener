# Tasks

## 1. README

- [x] 1.1 Rewrite `README.md`: opening for readers new to Logseq, who it is for and not for, install with mise and the Neovim plugin, one section per use with its docs link, documentation, license
- [x] 1.2 Remove the Project status section and the maturity, maintainer, release-target and CI claims

## 2. Assessment skill

- [x] 2.1 Update `.rulesync/skills/assess-readme-purpose/SKILL.md` to ask the questions the modified `repository-readme` spec asks, and run `rulesync generate`

## 3. Checks

- [x] 3.1 Run `assess-readme-style` and `assess-readme-purpose` on the new README and resolve every problem
- [x] 3.2 Run `mise run docs:check`, `mise run docs:links` and `mise run openspec:validate`
- [x] 3.3 Add an entry to `logseq-gardener-docs/journals/2026_12_16.md` linking Issue #1145
