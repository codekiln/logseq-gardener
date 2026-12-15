## Why

Several parity bugs came from a requirement that named pages but left out a case, such as a page that only links name (#1003), the pages Logseq makes for property keys (#1024) and the pages it creates in every graph (#1030). Each was found later by the replay or `parity:pages`. Issue #1004 proposal E asks for a checklist that a requirement naming pages must meet, so the next case is found while the requirement is written ([Issue #1015](https://github.com/codekiln/logseq-gardener/issues/1015)). codekiln added a rule for it on 2026-12-14: parity means what Logseq's app shows, and when the export and the app disagree, the app wins.

## What Changes

- A new RuleSync rule, `.rulesync/rules/logseq-parity.md`, says to match the Logseq app, links [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md), lists the page cases a requirement must cover, and says to search every capability for a missing case before closing its bug.
- `openspec/config.yaml` gives the spec artifact rules that point to it, so `openspec instructions specs` shows them.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `project-workflow`: a requirement that the parity rule exists and that OpenSpec's spec instructions point to it.

## Impact

- `.rulesync/rules/logseq-parity.md`, `openspec/config.yaml` and the docs journal. The generated tool files come from `rulesync generate`. No code changes.

## Citations

- [Issue #1004 · Parity loop: converge on real user journeys instead of a feature list](https://github.com/codekiln/logseq-gardener/issues/1004)
- [Logseq/Concept/Logical-Page](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/Logseq___Concept___Logical-Page.md)
- [My/Pref/Dev/AI/OpenSpec](https://github.com/codekiln/logseq-encode-garden/blob/main/pages/My___Pref___Dev___AI___OpenSpec.md)
